//! A page on which a number was joined at its point is read twice: with the joined numbers, and the old way, by the gaps alone.
//! What the joining does to one text can take a sign or a doubt from any other, so each text of the page is compared. It is
//! sure only where the old way gives the same text from the same signs and is sure of it. So no page can be sure here where the
//! old way is not: that holds by how this is made, and not by a measure.
//! Provenance: original code.

use crate::doubt::Doubt;
use crate::gap::Points;
use crate::ink::{Page, Refusal};
use crate::read::{Found, Read, Reader};
use crate::rows::{Lead, lead, rows};
use crate::seam::{Margin, Written};
use crate::sheet::Sheet;
use std::collections::BTreeMap;

impl Reader {
    /// All rows of a page as they were found, for `both.rs`. `held`, where rows aslant are looked for: the pieces of what is
    /// sure without them. Where there is no row aslant, it says nothing then.
    pub(crate) fn pass(
        &self,
        page: &Page,
        sheet: &Sheet,
        held: Option<&[bool]>,
    ) -> Result<Read, Refusal> {
        let leads: Vec<Lead> = page.named.iter().map(lead).collect();
        let found = rows(
            sheet.count(),
            &|which, frame| sheet.span(which, frame),
            page.cap,
            &leads,
            &|piece, frame, lines| self.says(sheet, piece, frame, lines),
            held,
        )?;
        if held.is_some() && !found.iter().any(|r| r.aslant) {
            return Ok(Read {
                texts: Vec::new(),
                left: 0,
            });
        }
        let points = Points::new(true);
        let mut read = self.texts(page, sheet, &leads, found.clone(), &points, held)?;
        if points.any_joined() {
            let old = self.texts(page, sheet, &leads, found, &Points::new(false), held)?;
            hold_against(&mut read.texts, &old.texts);
        }
        Ok(read)
    }
}

fn sorted(pieces: &[usize]) -> Vec<usize> {
    let mut all = pieces.to_vec();
    all.sort_unstable();
    all
}

/// The same letters from the same signs at the same place, read the same way, and the limit of the same size.
fn same(a: &Found, b: &Found) -> bool {
    let (one, other) = (a.claim.value(), b.claim.value());
    (&one.letters, one.area, a.turned) == (&other.letters, other.area, b.turned)
        && (a.named, a.limit) == (b.named, b.limit)
        && sorted(&a.pieces) == sorted(&b.pieces)
}

/// What the old texts say that share a sign with this one: those that lie within it as one reading, in the order in which
/// they are read, and each other one by itself.
pub(crate) fn readings(text: &Found, old: &[&Found]) -> Vec<String> {
    let within = |o: &&&Found| o.pieces.iter().all(|p| text.pieces.contains(p));
    let along = |o: &Found| {
        let (area, (sin, cos)) = (o.claim.value().area, text.turned.to_radians().sin_cos());
        (area.left + area.right) * cos - (area.top + area.bottom) * sin
    };
    let letters = |o: &&Found| o.claim.value().letters.clone();
    let mut parts: Vec<&Found> = old.iter().filter(within).copied().collect();
    parts.sort_by(|a, b| along(a).total_cmp(&along(b)));
    let parts: Vec<String> = parts.iter().map(letters).collect();
    let others = old.iter().filter(|o| !within(o)).map(letters);
    let all = std::iter::once(parts.join(" ")).chain(others);
    let value = &text.claim.value().letters;
    all.filter(|a| !a.is_empty() && a != value).collect()
}

/// Leaves a text sure only where the old way has the same one and is sure of it. Each other one has a mark, and what the old
/// way says as its first other reading. No doubt of the old way about the same text is lost.
fn hold_against(texts: &mut [Found], old: &[Found]) {
    let mut of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, text) in old.iter().enumerate() {
        for piece in &text.pieces {
            of.entry(*piece).or_default().push(i);
        }
    }
    for (i, text) in texts.iter_mut().enumerate() {
        // The texts that the file names come first, both times, and have no pieces.
        let mut which: Vec<usize> = match text.named {
            true => vec![i],
            false => {
                let all = text.pieces.iter().filter_map(|p| of.get(p));
                all.flatten().copied().collect()
            }
        };
        which.sort_unstable();
        which.dedup();
        let near: Vec<&Found> = which.iter().filter_map(|i| old.get(*i)).collect();
        let held = match near.as_slice() {
            [one] if same(text, one) => {
                if one.claim.margin() == Margin::Narrow {
                    let others = one.claim.others().iter().cloned();
                    others.for_each(|other| text.claim.or(other));
                }
                for doubt in one.claim.doubts() {
                    if text.claim.doubts().contains(doubt) {
                        continue;
                    }
                    match one.claim.others().first() {
                        // This doubt never stands without what the row says from its other end.
                        Some(other) if *doubt == Doubt::Turned => {
                            text.claim.turned(other.letters.clone());
                        }
                        _ => text.claim.doubt(*doubt),
                    }
                }
                one.claim.is_sure()
            }
            _ => {
                let area = text.claim.value().area;
                // The first one is put in last.
                for letters in readings(text, &near).into_iter().rev() {
                    let alts = Vec::new();
                    text.claim.or_first(Written {
                        letters,
                        area,
                        alts,
                    });
                }
                false
            }
        };
        if !held && text.claim.is_sure() {
            text.claim.doubt(Doubt::Beside);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seam::{Area, Claim};

    /// A level text that is sure, 10 wide from `left` on.
    fn text(letters: &str, left: f64, pieces: &[usize]) -> Found {
        let area = Area::of([left, 0.0, left + 10.0, 10.0]);
        let (letters, alts) = (letters.to_string(), Vec::new());
        Found {
            claim: Claim::only(Written {
                letters,
                area,
                alts,
            }),
            turned: 0.0,
            named: false,
            unread: Vec::new(),
            wide: Vec::new(),
            row: None,
            pieces: pieces.to_vec(),
            limit: None,
            aslant: false,
            agree: false,
        }
    }

    fn others(text: &Found) -> Vec<&str> {
        let all = text.claim.others().iter();
        all.map(|o| o.letters.as_str()).collect()
    }

    #[test]
    fn only_what_the_old_way_is_sure_of_too_stays_sure() {
        let mut doubtful = text("7", 40.0, &[7]);
        doubtful.claim.doubt(Doubt::Bare);
        let old = [
            text("6", 10.0, &[2]),
            text("1.", 0.0, &[0, 1]),
            text("25", 20.0, &[3, 4]),
            doubtful,
        ];
        let mut now = [
            text("1.6", 0.0, &[0, 1, 2]),
            text("25", 20.0, &[4, 3]),
            text("7", 40.0, &[7]),
            text("8", 60.0, &[9]),
        ];
        hold_against(&mut now, &old);
        let sure = now.each_ref().map(|t| t.claim.is_sure());
        assert_eq!(sure, [false, true, false, false]);
        assert_eq!(others(&now[0]), ["1. 6"], "in the order of reading");
        assert_eq!(now[2].claim.doubts(), [Doubt::Bare], "the old doubt");
        assert!(others(&now[3]).is_empty(), "the old way has nothing there");
    }

    #[test]
    fn a_text_that_lost_a_sign_to_a_joined_number_has_a_mark() {
        let old = [
            text("o", 0.0, &[0]),
            text("5", 10.0, &[2]),
            text(".-25", 0.0, &[1, 3, 4, 5]),
        ];
        let mut now = [text("0.5", 0.0, &[0, 1, 2]), text("-25", 0.0, &[3, 4, 5])];
        hold_against(&mut now, &old);
        assert!(now.iter().all(|t| !t.claim.is_sure()));
        assert_eq!(others(&now[0]), ["o 5", ".-25"]);
        assert_eq!(others(&now[1]), [".-25"]);
    }

    #[test]
    fn the_same_letters_elsewhere_turned_or_at_another_size_are_not_the_same() {
        let old = || text("8", 0.0, &[0]);
        let (mut turned, mut limit, mut moved) = (old(), old(), old());
        (turned.turned, limit.limit) = (180.0, Some(4));
        moved.pieces.push(1);
        for other in [turned, limit, moved] {
            let mut now = [other];
            hold_against(&mut now, &[old()]);
            assert!(!now[0].claim.is_sure());
        }
    }

    #[test]
    fn a_text_that_can_stand_on_its_head_the_old_way_keeps_the_other_reading() {
        let mut old = text("66", 0.0, &[0, 1]);
        old.claim.turned("99".to_string());
        let mut now = [text("66", 0.0, &[0, 1])];
        hold_against(&mut now, &[old]);
        assert_eq!(now[0].claim.doubts(), [Doubt::Turned]);
        assert_eq!(others(&now[0]), ["99"]);
    }

    #[test]
    fn a_named_text_keeps_the_doubt_that_it_has_the_old_way() {
        let mut named = text("R5", 0.0, &[]);
        named.named = true;
        let mut old = named.clone();
        let mut now = [named];
        hold_against(&mut now, std::slice::from_ref(&old));
        assert!(now[0].claim.is_sure());
        old.claim.doubt(Doubt::Beside);
        hold_against(&mut now, &[old]);
        assert_eq!(now[0].claim.doubts(), [Doubt::Beside]);
    }
}
