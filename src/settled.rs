//! Is a small ring at the head of a number the sign of its degrees, or the 0 of a limit? Both are the same ink. It is settled
//! only when exactly one of the two readings fits all that stands at the number: the size, the ring, and each small sign beside,
//! above or below it, also one that belongs to no text. If not, no text of them is sure.
//! Provenance: original code. The places are those of `limits`.

use crate::doubt::Doubt;
use crate::form::{digit_like, letter, ring};
use crate::frame::{Frame, LEVEL, Lines, Span};
use crate::ink::Refusal;
use crate::limits::{BELOW, GAP, LEAST, LOWER, REACH, is_high, lower};
use crate::read::{Found, Reader};
use crate::rows::{count_pair, count_pairs};
use crate::seam::Written;
use crate::sheet::Sheet;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// A ring is at least this part of the height of its number, and its middle is less than this far above the head of it.
const SMALL: f64 = 0.2;
const ABOVE: f64 = 0.8;

/// A small sign at a number: its piece, its box in the frame of the number, and the text that it is in.
#[derive(Clone, Copy)]
struct Near {
    piece: usize,
    span: Span,
    text: Option<usize>,
}

/// A number with a ring at its head.
struct Group {
    size: usize,
    last: Span,
    ring: Near,
    others: Vec<Near>,
    /// Texts as high as the number, right behind a small sign that is in no text with them: it can be their sign.
    next: Vec<usize>,
}

fn is_number(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        && text.ends_with(|c: char| c.is_ascii_digit())
        && text.chars().all(|c| c.is_ascii_digit() || ".,".contains(c))
}

/// Without its blanks, this is a number with its degree sign, and behind it nothing or a whole text.
fn is_angle(text: &str) -> bool {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    text.split_once('°').is_some_and(|(size, rest)| {
        let limit = rest.strip_prefix(['±', '+', '-']);
        size.ends_with(|c: char| c.is_ascii_digit())
            && !rest.starts_with('°')
            && limit.is_none_or(|l| l.starts_with(|c: char| c.is_ascii_digit() || c == '.'))
    })
}

/// Lower than the signs of the number, and no long line.
fn low(last: &Span, sign: &Span) -> bool {
    sign.high() < LEAST * last.high() && sign.wide() <= last.high() || lower(last, sign)
}

impl Group {
    /// The ring can be a limit by its place and its height.
    fn is_far(&self) -> bool {
        let (gap, high) = (self.ring.span.u0 - self.last.u1, self.last.high());
        gap >= GAP[0] * high && self.ring.span.high() >= LEAST * high
    }

    /// The ring is in the text of the number and was read as its sign, and no small sign is left over.
    fn is_angle(&self, texts: &[Found]) -> bool {
        self.ring.text == Some(self.size) && is_angle(&texts[self.size].claim.value().letters)
    }

    /// The ring is a limit of 0, and all the others are one lower limit below it, with its minus.
    fn is_limits(&self, texts: &[Found]) -> bool {
        let limit = |near: &Near| {
            let text = near.text.map(|i| &texts[i])?;
            let of = |piece| texts[self.size].pieces.contains(&piece);
            text.limit.is_some_and(of).then_some(text)
        };
        let zero = limit(&self.ring).is_some_and(|t| t.claim.value().letters == "0");
        let middle = (self.ring.span.v0 + self.ring.span.v1) / 2.0;
        let below = |near: &Near| {
            let letters = limit(near).and_then(|t| t.claim.value().letters.strip_prefix('-'));
            letters.is_some_and(is_number)
                && near.span.v0 > middle
                && near.text == self.others[0].text
        };
        let begins = self.others.iter().map(|n| n.span.u0);
        let begins = begins.fold(f64::MAX, f64::min) - self.last.u1;
        zero && self.is_far()
            && begins <= GAP[1] * self.last.high()
            && self.others.iter().all(below)
    }

    /// Exactly one reading fits. A ring that can be a limit by its place and has no limit below it can be both.
    fn is_settled(&self, texts: &[Found]) -> bool {
        match self.others.iter().any(|n| n.text != Some(self.size)) {
            true => self.is_limits(texts),
            false => self.is_angle(texts) && !self.is_far(),
        }
    }

    /// No text of the group is sure, and each has its other reading, where it has one.
    fn mark(&self, texts: &mut [Found]) {
        let all = self.others.iter().chain([&self.ring]);
        let mut which: Vec<usize> = all.filter_map(|n| n.text).chain([self.size]).collect();
        which.extend(&self.next);
        which.sort_unstable();
        which.dedup();
        for i in which {
            let text = &mut texts[i];
            let value = text.claim.value();
            let (letters, area) = (value.letters.trim(), value.area);
            let other = if i == self.size {
                match letters.split_once('°') {
                    Some((size, rest)) => Some(format!("{} 0{rest}", size.trim_end())),
                    None if self.ring.text == Some(i) => None,
                    None => Some(format!("{letters}°")),
                }
            } else if self.ring.text == Some(i) {
                let rest: String = letters.chars().skip(1).collect();
                Some(if letters.starts_with('°') { "0" } else { "°" }.to_string() + &rest)
            } else {
                let sign = if self.next.contains(&i) { '±' } else { '-' };
                is_number(letters).then(|| format!("{sign}{letters}"))
            };
            if let Some(letters) = other {
                let alts = Vec::new();
                let other = Written {
                    letters,
                    area,
                    alts,
                };
                text.claim.or(other);
            }
            if !text.claim.doubts().contains(&Doubt::Limit) {
                text.claim.doubt(Doubt::Limit);
            }
        }
    }
}

impl Reader {
    /// What a piece can be by itself, in a row with the heads and feet of `last`.
    fn can_be(&self, sheet: &Sheet, piece: usize, frame: &Frame, last: &Span) -> Vec<char> {
        let lines = Lines {
            top: last.v0,
            base: last.v1,
            placed: true,
        };
        let seen = sheet.seen(&[piece], frame, &lines);
        seen.map_or(Vec::new(), |(input, _)| {
            let sign = sheet.once.sign(&self.judge, &input);
            [&[sign.letter][..], &sign.alts].concat()
        })
    }

    /// The groups of one number. `near`: all that stands in its reach.
    fn groups(
        &self,
        sheet: &Sheet,
        texts: &[Found],
        size: usize,
        near: &[Near],
        pairs: &mut usize,
    ) -> Result<Vec<Group>, Refusal> {
        let (frame, mut out) = (LEVEL.turn(texts[size].turned), Vec::new());
        let own: Vec<&Near> = near.iter().filter(|n| n.text == Some(size)).collect();
        for one in near {
            count_pairs(pairs, own.len())?;
            // The sign before the ring is the nearest one of the number that is clearly higher.
            let middle = (one.span.v0 + one.span.v1) / 2.0;
            let before = own.iter().filter(|n| {
                let (s, high) = (&n.span, n.span.high());
                is_high(s, &one.span)
                    && (SMALL * high..=LOWER * high).contains(&one.span.high())
                    && middle > s.v0 - ABOVE * high
                    && (-0.1 * high..=REACH * high).contains(&(one.span.u0 - s.u1))
            });
            let Some(before) = before.max_by(|a, b| a.span.u1.total_cmp(&b.span.u1)) else {
                continue;
            };
            let last = before.span;
            // What stands in a text with signs as high as the number, or in a word, is no limit, and a 0 behind the sign of its
            // limit is no ring alone.
            let tall = |i: usize| {
                let mut spans = texts[i].pieces.iter().map(|p| sheet.span(&[*p], &frame));
                i != size && spans.any(|s| !low(&last, &s))
            };
            let word = |i: usize| {
                let letters = texts[i].claim.value().letters.chars();
                i != size && letters.filter(|c| letter(*c)).count() > 1
            };
            let other = |i: usize| tall(i) || word(i);
            let within = |i: usize| {
                let rest = texts[i].claim.value().letters.strip_prefix(['+', '-', '±']);
                i != size && texts[i].limit.is_some() && rest.is_some_and(is_number)
            };
            // It begins the text of the plus and minus behind it, or is a text alone.
            let begins = |i: usize| {
                let mut letters = texts[i].claim.value().letters.chars();
                let ringed = letters.next().is_some_and(|c| ring(c) || c == '°');
                let next = letters.find(|c| !c.is_whitespace());
                let first = texts[i].pieces.first() == Some(&one.piece);
                first && ringed && next.is_none_or(|c| "±+-".contains(c))
            };
            // A sign of the number itself goes on right behind it, as high as the others: a 0 that was written small.
            let inner = own.iter().any(|n| {
                let gap = n.span.u0 - one.span.u1;
                one.text == n.text
                    && (0.0..GAP[0] * last.high()).contains(&gap)
                    && !low(&last, &n.span)
            });
            let is_ring = |c: &char| ring(*c) || *c == '°';
            let is_digit = |c: &char| digit_like(*c);
            if one
                .text
                .is_some_and(|i| other(i) && !begins(i) || within(i))
                || inner && !texts[size].claim.value().letters.contains('°')
                || !self
                    .can_be(sheet, one.piece, &frame, &last)
                    .iter()
                    .any(is_ring)
                || !self
                    .can_be(sheet, before.piece, &frame, &last)
                    .iter()
                    .any(is_digit)
            {
                continue;
            }
            // Each text near it is measured once.
            let mut no_limit: BTreeMap<usize, bool> = BTreeMap::new();
            for i in near.iter().filter_map(|n| n.text) {
                if let Entry::Vacant(free) = no_limit.entry(i) {
                    count_pairs(pairs, texts[i].pieces.len())?;
                    free.insert(other(i));
                }
            }
            let other = |i: usize| no_limit.get(&i).is_some_and(|no| *no);
            count_pairs(pairs, near.len())?;
            let small = |n: &&Near| {
                let behind = (n.span.u0 - last.u1) / last.high();
                n.piece != one.piece
                    && low(&last, &n.span)
                    && (-0.05..=REACH).contains(&behind)
                    && n.span.v1 > last.v0
                    && n.span.v0 < last.v1 + BELOW * last.high()
                    && !n.text.is_some_and(other)
            };
            let others: Vec<Near> = near.iter().filter(small).copied().collect();
            count_pairs(pairs, near.len().saturating_mul(others.len()))?;
            // Farther off than a limit begins, it can only be one alone that ends with the limit below it.
            let between = |o: &Near| o.text != Some(size) && o.span.u0 < one.span.u0;
            let past = one.span.u0 - last.u1 > GAP[1] * last.high();
            let alone = |i: usize| texts[i].claim.value().letters.chars().count() == 1;
            if past && !(one.text.is_none_or(alone) && others.iter().any(between)) {
                continue;
            }
            let goes_on = |n: &&Near| {
                let loose = others.iter().filter(|o| o.text != Some(size));
                let mut before = loose.filter(|o| o.text != n.text && o.span.u1 < n.span.u1);
                !low(&last, &n.span)
                    && n.text.is_some_and(|i| i != size)
                    && before.any(|o| {
                        let [along, down] = o.span.shared(&n.span);
                        -along < last.high() && down > 0.0
                    })
            };
            let next = near.iter().filter(goes_on).filter_map(|n| n.text);
            out.push(Group {
                size,
                last,
                ring: *one,
                next: next.collect(),
                others,
            });
        }
        Ok(out)
    }

    /// Marks each text of a group in which the ring is not settled.
    pub(crate) fn settled(&self, sheet: &Sheet, texts: &mut [Found]) -> Result<(), Refusal> {
        let mut of: Vec<Option<usize>> = vec![None; sheet.count()];
        for (i, text) in texts.iter().enumerate() {
            text.pieces.iter().for_each(|piece| of[*piece] = Some(i));
        }
        // From the left, so that only what begins near a number is looked at.
        let boxes: Vec<Span> = (0..of.len()).map(|i| sheet.span(&[i], &LEVEL)).collect();
        let mut order: Vec<usize> = (0..boxes.len()).collect();
        order.sort_by(|a, b| boxes[*a].u0.total_cmp(&boxes[*b].u0));
        let (mut pairs, mut groups) = (0, Vec::new());
        for (size, text) in texts.iter().enumerate() {
            let number = text
                .claim
                .value()
                .letters
                .contains(|c: char| c.is_ascii_digit());
            if text.limit.is_some() || text.pieces.is_empty() || !number {
                continue;
            }
            let frame = LEVEL.turn(text.turned);
            let high = text.pieces.iter().map(|p| sheet.span(&[*p], &frame).high());
            let reach = REACH * high.fold(0.0, f64::max);
            let here = sheet.span(&text.pieces, &LEVEL);
            let from = order.partition_point(|i| boxes[*i].u0 < here.u0 - 2.0 * reach);
            let mut near = Vec::new();
            for i in &order[from..] {
                if boxes[*i].u0 > here.u1 + reach {
                    break;
                }
                count_pair(&mut pairs)?;
                if -here.shared(&boxes[*i])[1] <= reach {
                    near.push(Near {
                        piece: *i,
                        span: sheet.span(&[*i], &frame),
                        text: of[*i],
                    });
                }
            }
            groups.extend(self.groups(sheet, texts, size, &near, &mut pairs)?);
        }
        for group in groups
            .iter()
            .filter(|g| !g.is_settled(texts))
            .collect::<Vec<_>>()
        {
            group.mark(texts);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_with_its_sign_and_a_whole_text_behind_it_is_an_angle() {
        for text in ["45°", "7.5 °", "45°±1", "45° ±0.5°", "2X45°", "45°30'"] {
            assert!(is_angle(text), "{text}");
        }
        for text in ["45", "450", "45-°", "45°±", "45°-", "°", "R°", "45°°"] {
            assert!(!is_angle(text), "{text}");
        }
    }

    #[test]
    fn a_limit_without_its_sign_is_a_number() {
        assert!(is_number("0.2") && is_number(".2") && is_number("1"));
        assert!(!is_number("-0.2") && !is_number("") && !is_number("2°") && !is_number("0."));
    }
}
