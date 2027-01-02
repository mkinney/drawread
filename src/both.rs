//! Two readings of one page: without any row aslant, and with them. The first one is kept whole, and a row aslant comes into its
//! place only so:
//! - It takes the signs of a sure text only when it is longer, with all of them and more, and three of its signs or more agree
//!   (`Draft::agree`). Else the sure text stays, and there is no row aslant. Nor do fewer than three tear a text apart that could
//!   be read, with a mark.
//! - No sign that the first reading handed on goes out of the answer: what is in no new text stays a text of its own.
//!
//! And nothing that is new is sure, whatever stands beside what: `hold` lets a text out as the first reading has it, or with the
//! doubt `Aslant` and what the first reading says of its signs. So no page can be sure here where the first reading is not: that
//! holds by how this is made, and not by a measure.
//!
//! Provenance: original code.

use std::collections::{BTreeMap, BTreeSet};

use crate::doubt::Doubt;
use crate::ink::{Page, Refusal};
use crate::read::{Found, Read, Reader};
use crate::seam::Written;
use crate::sheet::Sheet;
use crate::twice::readings;

impl Reader {
    /// The reading without any row aslant. `large`: how much ink was left out of this sheet.
    fn first(&self, page: &Page, sheet: &Sheet, large: usize) -> Result<Read, Refusal> {
        let mut first = self.pass(page, sheet, None)?;
        first.left += large;
        Ok(first)
    }

    /// The texts of a page without any row aslant, for the judge of the rule (tests/judge/aslant.py).
    #[cfg(feature = "inside")]
    pub(crate) fn found_level(&self, page: &Page) -> Result<Read, Refusal> {
        let (sheet, large) = Sheet::of(page)?;
        self.first(page, &sheet, large)
    }

    /// The texts of a page, for `door.rs`.
    pub fn found(&self, page: &Page) -> Result<Read, Refusal> {
        let (sheet, large) = Sheet::of(page)?;
        let first = self.first(page, &sheet, large)?;
        let mut held = vec![false; sheet.count()];
        for text in first.texts.iter().filter(|t| t.claim.is_sure()) {
            text.pieces.iter().for_each(|i| held[*i] = true);
        }
        // A page on which it is too much to look for rows aslant was read without them.
        let mut read = match self.pass(page, &sheet, Some(&held)) {
            Ok(second) if second.texts.iter().any(|t| t.aslant) => Read {
                texts: both(first.texts, second.texts),
                left: first.left,
            },
            _ => first,
        };
        self.hold_sure(page, &sheet, &mut read.texts);
        Ok(read)
    }
}

fn root(of: &mut [usize], mut i: usize) -> usize {
    while of[i] != i {
        of[i] = of[of[i]];
        i = of[i];
    }
    i
}

/// The texts in groups: two that have a piece in common are of one group.
fn groups(texts: &[&Found]) -> Vec<Vec<usize>> {
    let mut of: Vec<usize> = (0..texts.len()).collect();
    let mut first: BTreeMap<usize, usize> = BTreeMap::new();
    for (at, text) in texts.iter().enumerate() {
        for piece in &text.pieces {
            let before = *first.entry(*piece).or_insert(at);
            let (a, b) = (root(&mut of, before), root(&mut of, at));
            of[a.max(b)] = a.min(b);
        }
    }
    let mut groups = vec![Vec::new(); texts.len()];
    (0..texts.len()).for_each(|i| groups[root(&mut of, i)].push(i));
    groups
}

/// The same letters from the same pieces?
fn same(a: &Found, b: &Found) -> bool {
    let all = |t: &Found| t.pieces.iter().copied().collect::<BTreeSet<usize>>();
    a.claim.value().letters == b.claim.value().letters && all(a) == all(b)
}

/// In which of these texts each piece stands.
fn homes<'a>(texts: impl Iterator<Item = &'a Found>) -> BTreeMap<usize, usize> {
    let each = texts.enumerate();
    each.flat_map(|(at, t)| t.pieces.iter().map(move |i| (*i, at)))
        .collect()
}

/// The texts that have a piece of this one.
fn met(text: &Found, home: &BTreeMap<usize, usize>) -> BTreeSet<usize> {
    let all = text.pieces.iter().filter_map(|i| home.get(i).copied());
    all.collect()
}

/// What stands in the place of these texts of the first reading, by these of the second one; none: they stay.
fn instead(first: &[&Found], second: &[&Found]) -> Option<Vec<Found>> {
    if !second.iter().any(|t| t.aslant) {
        return None;
    }
    let home = homes(first.iter().copied());
    // What three signs that agree take something from: the rest of it stands for itself.
    let agree = second.iter().filter(|t| t.agree);
    let taken: BTreeSet<usize> = agree.flat_map(|t| met(t, &home)).collect();
    let stays = |text: &Found, at: usize| {
        let own = first[at];
        let torn = own.pieces.iter().any(|i| !text.pieces.contains(i));
        let longer = !torn && text.pieces.iter().any(|i| !own.pieces.contains(i));
        let readable = !own.claim.doubts().contains(&Doubt::Unknown);
        match own.claim.is_sure() {
            true => !same(own, text) && !(longer && text.agree),
            false => readable && torn && !text.agree && (text.aslant || !taken.contains(&at)),
        }
    };
    // Level signs that are each sure, such as the numbers of items along a line aslant, are no row.
    let level = |own: &Found| own.claim.is_sure() && own.turned % 90.0 == 0.0;
    let mut left = home.clone();
    for text in second {
        let all = met(text, &home);
        let apart = text.aslant && all.len() > 1 && all.iter().all(|at| level(first[*at]));
        if apart || all.into_iter().any(|at| stays(text, at)) {
            return None;
        }
        text.pieces.iter().for_each(|i| {
            left.remove(i);
        });
    }
    let left: BTreeSet<usize> = left.into_values().collect();
    let left = left.into_iter().map(|at| first[at]);
    Some(second.iter().copied().chain(left).cloned().collect())
}

/// The one way out. A text that the first reading has too, the same letters from the same signs, is that one as it is. Each other
/// one has the doubt `Aslant`, and what the first reading says of its signs as its first other reading.
fn hold(texts: &mut [Found], first: &[Found]) {
    let home = homes(first.iter());
    // What the file names has no pieces, and comes from the first reading only.
    for text in texts.iter_mut().filter(|t| !t.named) {
        let near: Vec<&Found> = met(text, &home).into_iter().map(|at| &first[at]).collect();
        if let Some(own) = near.iter().find(|own| same(own, text)) {
            *text = (*own).clone();
            continue;
        }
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
        text.claim.doubt(Doubt::Aslant);
    }
}

/// The answer, from the texts of both readings.
fn both(first: Vec<Found>, second: Vec<Found>) -> Vec<Found> {
    let all: Vec<&Found> = first.iter().chain(&second).collect();
    let mut texts = Vec::new();
    for group in groups(&all) {
        let (before, now): (Vec<usize>, Vec<usize>) =
            group.into_iter().partition(|i| *i < first.len());
        let of = |some: Vec<usize>| -> Vec<&Found> { some.into_iter().map(|i| all[i]).collect() };
        let (before, now) = (of(before), of(now));
        match instead(&before, &now) {
            Some(new) => texts.extend(new),
            None => texts.extend(before.into_iter().cloned()),
        }
    }
    hold(&mut texts, &first);
    texts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seam::{Area, Claim};

    /// A text from these pieces. `row`: nothing for a level one, else whether three signs of the row aslant agree.
    fn text(letters: &str, pieces: &[usize], sure: bool, row: Option<bool>) -> Found {
        let mut claim = Claim::only(Written {
            letters: letters.to_string(),
            area: Area::of([0.0; 4]),
            alts: Vec::new(),
        });
        if !sure {
            claim.doubt(Doubt::Bare);
        }
        Found {
            claim,
            turned: 0.0,
            named: false,
            unread: Vec::new(),
            wide: Vec::new(),
            row: None,
            pieces: pieces.to_vec(),
            limit: None,
            aslant: row.is_some(),
            agree: row == Some(true),
        }
    }

    /// Each text of the answer, with its other readings behind it, and a `?` when it is not sure.
    fn said(first: Vec<Found>, second: Vec<Found>) -> Vec<String> {
        let say = |t: &Found| {
            let others = t
                .claim
                .others()
                .iter()
                .map(|o| format!(" or {}", o.letters));
            let sure = if t.claim.is_sure() { "" } else { "?" };
            t.claim.value().letters.clone() + sure + &others.collect::<String>()
        };
        both(first, second).iter().map(say).collect()
    }

    #[test]
    fn two_signs_take_nothing_that_was_sure() {
        let first = vec![text("8", &[0], true, None), text("0", &[1], false, None)];
        let second = vec![text("80", &[0, 1], true, Some(false))];
        assert_eq!(said(first, second), ["8", "0?"]);
    }

    #[test]
    fn three_signs_that_agree_take_it_with_a_doubt_and_the_other_reading() {
        let first = || {
            vec![
                text("2", &[0], true, None),
                text("50", &[1, 2], false, None),
            ]
        };
        let second = vec![text("250", &[0, 1, 2], true, Some(true))];
        assert_eq!(said(first(), second), ["250? or 2 50"]);
        let fewer = vec![text("250", &[0, 1, 2], true, Some(false))];
        assert_eq!(said(first(), fewer), ["2", "50?"], "three that do not");
    }

    #[test]
    fn what_was_sure_goes_only_into_a_longer_text() {
        let first = || vec![text("80.90", &[0, 1, 2, 3, 4], true, None)];
        let without_its_point = vec![text("8090", &[0, 1, 3, 4], true, Some(true))];
        assert_eq!(said(first(), without_its_point), ["80.90"]);
        let in_two = vec![text("80 .90", &[0, 1, 2, 3, 4], true, Some(true))];
        assert_eq!(said(first(), in_two), ["80.90"]);
    }

    #[test]
    fn what_is_new_is_never_sure() {
        let first = || vec![text("2", &[0], false, None), text("5", &[1], false, None)];
        let two = vec![text("25", &[0, 1], true, Some(false))];
        assert_eq!(said(first(), two), ["25? or 2 5"]);
        let three = vec![text("250", &[0, 1, 2], true, Some(true))];
        assert_eq!(said(first(), three), ["250? or 2 5"]);
    }

    #[test]
    fn the_rest_of_a_text_that_three_signs_take_from_is_marked() {
        let second = || {
            vec![
                text("200", &[0, 2, 3], true, Some(true)),
                text("5", &[1], true, None),
            ]
        };
        let first = |sure| vec![text("25", &[0, 1], sure, None)];
        assert_eq!(said(first(false), second()), ["200? or 25", "5? or 25"]);
        assert_eq!(
            said(first(true), second()),
            ["25"],
            "a sure one stays whole"
        );
        let second = vec![
            text("20", &[0, 2], true, Some(false)),
            text("5", &[1], true, None),
        ];
        let first = vec![text("25", &[0, 1], false, None)];
        assert_eq!(said(first, second), ["25?"], "two do not tear it apart");
    }

    #[test]
    fn a_doubt_about_the_same_signs_stays() {
        let first = || vec![text("80", &[0, 1], false, None)];
        let second = vec![text("80", &[1, 0], true, Some(false))];
        assert_eq!(said(first(), second), ["80?"]);
    }

    /// By name, as CHANGELOG.md promises it: that the text is not sure is not enough.
    #[test]
    fn the_doubt_of_a_text_aslant_has_its_name() {
        let row = || vec![text("250", &[0, 1, 2], true, Some(true))];
        let of_sure = vec![text("2", &[0], true, None), text("5", &[1], false, None)];
        let of_nothing = vec![text("2", &[9], true, None)];
        for first in [of_sure, of_nothing] {
            let texts = both(first, row());
            let new = texts.iter().find(|t| t.claim.value().letters == "250");
            assert_eq!(new.unwrap().claim.doubts(), [Doubt::Aslant]);
        }
        let same = both(vec![text("250", &[2, 1, 0], true, None)], row());
        assert!(same.len() == 1 && same[0].claim.is_sure() && !same[0].aslant);
    }

    #[test]
    fn level_signs_that_are_each_sure_stay_apart() {
        let first = |turned: f64| {
            let one = |i: usize| Found {
                turned,
                ..text(["3", "5", "9"][i], &[i], true, None)
            };
            (0..3).map(one).collect()
        };
        let row = || vec![text("359", &[0, 1, 2], true, Some(true))];
        assert_eq!(said(first(0.0), row()), ["3", "5", "9"]);
        assert_eq!(said(first(90.0), row()), ["3", "5", "9"]);
        assert_eq!(said(first(30.0), row()), ["359? or 3 5 9"]);
    }

    #[test]
    fn no_sign_goes_out_of_the_answer() {
        let first = vec![
            text("4X", &[3, 0], false, None),
            text("7", &[9], true, None),
        ];
        let second = vec![text("62", &[0, 1], true, Some(true))];
        assert_eq!(said(first, second), ["62? or 4X", "4X?", "7"]);
    }
}
