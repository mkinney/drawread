//! From the signs of a row as they were read to what is handed on: the letters, what else each sign can be, the other
//! readings of the whole text, how clear the choice is, and each doubt. Nothing that was doubtful is left out here.
//! Provenance: original code. The form of the claim is in `seam.rs`.

use crate::doubt::Doubt;
use crate::form::bar;
use crate::judge::Sign;
use crate::limits::LOWER;
use crate::line::letters;
use crate::net::NONE;
use crate::seam::{Alt, Area, Claim, Margin, Written};
use crate::signs::small;

/// A gap before a digit that is wider than this part of a capital has room for a point.
const ROOM: f64 = 0.3;
/// A blank between two digits that is narrower than this part of a capital can be the room of one number: `3 4` and 34.
const LOOSE: f64 = 0.9;
/// A 1 and a 3 with less than this part of a capital between them can be the two halves of a B of a stencil.
const CUT: f64 = 0.1;

/// A row as it was read, and what is known about how it was read.
pub struct Said<'a> {
    pub signs: &'a [Sign],
    pub breaks: &'a [bool],
    /// The breaks of the old reading, by the gaps alone. Where the two readings are not the same, none of them is sure.
    pub old: &'a [bool],
    /// The row was two that were put together.
    pub cut: bool,
    /// The gap before this sign stands at a point, and can be a blank or not.
    pub open: &'a [bool],
    /// The gap before each sign, in heights of a capital.
    pub gaps: &'a [f64],
    /// The height of each sign.
    pub tall: &'a [f64],
    pub area: Area,
    /// What the row says when it is read from its other end, where that is a reading too.
    pub other: Option<String>,
    pub coarse: bool,
    /// The picture is so coarse that a point can be lost in it.
    pub faint: bool,
    pub framed: bool,
    pub crossed: bool,
}

/// The text with a point in each gap before a digit where one can have been lost; none when there is no such gap.
fn with_points(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let mut out: Vec<char> = text.chars().collect();
    let mut found = false;
    for i in (1..said.signs.len()).rev() {
        let (before, here) = (said.signs[i - 1].letter, said.signs[i].letter);
        let room = said.gaps.get(i).is_some_and(|g| *g > ROOM);
        if !(room && here.is_ascii_digit() && !".,".contains(before)) {
            continue;
        }
        found = true;
        match (said.breaks[i], places[i].checked_sub(1)) {
            (true, Some(blank)) => out[blank] = '.',
            _ => out.insert(places[i], '.'),
        }
    }
    found.then(|| out.into_iter().collect())
}

/// The text without the blanks between two digits that can be one number; none when there is no such blank.
fn without_blanks(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let mut out: Vec<char> = text.chars().collect();
    let digit = |i: usize| said.signs[i].letter.is_ascii_digit();
    let mut found = false;
    for i in (1..said.signs.len()).rev() {
        let near = said.gaps.get(i).is_some_and(|g| *g < LOOSE);
        if said.breaks[i] && near && digit(i - 1) && digit(i) {
            out.remove(places[i] - 1);
            found = true;
        }
    }
    found.then(|| out.into_iter().collect())
}

/// The text with a blank in each open gap that has none, and without the blank where it has one; none when no gap is open.
fn other_gaps(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let mut out: Vec<char> = text.chars().collect();
    let mut found = false;
    for i in (1..said.signs.len()).rev() {
        if said.open.get(i) != Some(&true) {
            continue;
        }
        found = true;
        if said.breaks[i] {
            out.remove(places[i] - 1);
        } else {
            out.insert(places[i], ' ');
        }
    }
    found.then(|| out.into_iter().collect())
}

/// The text with a blank before its last digits where they are lower than the rest: 40 can be a 4 with a limit of 0.
fn with_limit(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let digit = |i: usize| said.signs[i].letter.is_ascii_digit();
    let lower = |j: usize, i: usize| match (said.tall.get(j), said.tall.get(i)) {
        (Some(limit), Some(size)) => *limit <= LOWER * size,
        _ => false,
    };
    let limit = |i: &usize| {
        let mut rest = *i..said.signs.len();
        let fits = |j: usize| match digit(j) {
            true => lower(j, i - 1),
            false => ".,".contains(said.signs[j].letter),
        };
        digit(i - 1) && digit(*i) && !said.breaks[*i] && rest.all(fits)
    };
    let at = (1..said.signs.len()).find(limit)?;
    let mut out: Vec<char> = text.chars().collect();
    out.insert(places[at], ' ');
    Some(out.into_iter().collect())
}

/// The text with a B for each 1 that stands close at a 3; none when there is no such pair.
fn with_b(said: &Said, text: &str, places: &[usize]) -> Option<String> {
    let mut out: Vec<char> = text.chars().collect();
    let mut found = false;
    for i in (1..said.signs.len()).rev() {
        let close = said.gaps.get(i).is_some_and(|g| *g < CUT);
        if close && bar(said.signs[i - 1].letter) && said.signs[i].letter == '3' {
            out[places[i]] = 'B';
            out.remove(places[i - 1]);
            found = true;
        }
    }
    found.then(|| out.into_iter().collect())
}

pub fn claim(said: &Said) -> Claim {
    let (text, places) = letters(said.signs, said.breaks);
    let narrow = said.signs.iter().any(|s| !s.sure || s.open);
    let mut alts = Vec::new();
    let mut second: Vec<char> = text.chars().collect();
    for (sign, at) in said.signs.iter().zip(&places) {
        alts.extend(sign.alts.iter().map(|letter| Alt {
            at: *at,
            letter: *letter,
        }));
        let counts = !narrow || !sign.sure || sign.open;
        let next = sign.alts.first().filter(|_| counts);
        if let (Some(next), Some(place)) = (next, second.get_mut(*at)) {
            *place = *next;
        }
    }
    let second: String = second.into_iter().collect();
    let pointed = with_points(said, &text, &places).filter(|_| said.faint);
    let whole = without_blanks(said, &text, &places);
    let gaps = other_gaps(said, &text, &places);
    let old = Some(letters(said.signs, said.old).0).filter(|old| *old != text);
    let cut = with_b(said, &text, &places);
    let limit = with_limit(said, &text, &places);
    let area = said.area;
    let as_text = |letters: String| Written {
        letters,
        area,
        alts: Vec::new(),
    };
    let mut others: Vec<Written> = Vec::new();
    others.extend(said.other.clone().map(as_text));
    others.extend(pointed.clone().map(as_text));
    others.extend(whole.clone().map(as_text));
    others.extend(old.clone().map(as_text));
    others.extend(
        gaps.clone()
            .filter(|g| old.as_ref() != Some(g))
            .map(as_text),
    );
    others.extend(cut.clone().map(as_text));
    others.extend(limit.clone().map(as_text));
    others.extend(Some(second).filter(|s| *s != text).map(as_text));
    let lost = said
        .signs
        .iter()
        .any(|s| s.letter == NONE || ((!s.sure || s.open) && s.alts.is_empty()));
    let bare = said.signs.iter().all(|s| s.bare || small(s.letter));
    let other = [&pointed, &whole, &old, &gaps, &cut, &limit]
        .into_iter()
        .any(Option::is_some);
    let margin = match narrow || other {
        true => Margin::Narrow,
        false => Margin::Clear,
    };
    let value = Written {
        letters: text,
        area,
        alts,
    };
    let mut claim = Claim::among(value, others, margin);
    let doubts = [
        (lost, Doubt::Unknown),
        (bare, Doubt::Bare),
        (said.other.is_some(), Doubt::Turned),
        (said.coarse, Doubt::Coarse),
        (pointed.is_some(), Doubt::Point),
        (said.framed, Doubt::Framed),
        (said.crossed, Doubt::Crossed),
        // Two rows were put together, and it did not come out as one number.
        (said.cut && old.is_none(), Doubt::Beside),
    ];
    for (_, doubt) in doubts.into_iter().filter(|(is, _)| *is) {
        claim.doubt(doubt);
    }
    claim
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sign(letter: char, sure: bool, alts: &[char]) -> Sign {
        Sign {
            letter,
            alts: alts.to_vec(),
            sure,
            open: false,
            bare: false,
            nothing: false,
        }
    }

    fn said<'a>(signs: &'a [Sign], breaks: &'a [bool], gaps: &'a [f64]) -> Said<'a> {
        Said {
            signs,
            breaks,
            old: breaks,
            cut: false,
            open: &[],
            gaps,
            tall: &[],
            area: Area::of([0.0, 0.0, 1.0, 1.0]),
            other: None,
            coarse: false,
            faint: false,
            framed: false,
            crossed: false,
        }
    }

    #[test]
    fn a_sure_row_is_clear_and_an_unsure_sign_makes_it_narrow_with_its_candidates() {
        let signs = [sign('1', true, &[]), sign('7', true, &[])];
        let sure = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert_eq!(
            (sure.value().letters.as_str(), sure.margin()),
            ("17", Margin::Only)
        );
        assert!(sure.doubts().is_empty() && sure.others().is_empty());
        let signs = [sign('1', false, &['7']), sign('7', true, &['1'])];
        let open = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert_eq!(open.margin(), Margin::Narrow);
        assert_eq!(
            open.others()[0].letters,
            "77",
            "only the unsure sign changes in the second reading"
        );
        assert_eq!(open.value().alts.len(), 2);
    }

    #[test]
    fn a_sign_that_is_not_known_is_a_doubt() {
        let signs = [sign('2', true, &[]), sign(NONE, false, &[])];
        let lost = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert_eq!(lost.value().letters, "2\u{fffd}");
        assert!(lost.doubts().contains(&Doubt::Unknown));
    }

    #[test]
    fn an_open_sign_without_a_candidate_keeps_its_doubt() {
        let mut signs = [sign('A', true, &[]), sign('s', true, &[])];
        signs[1].open = true;
        let open = claim(&said(&signs, &[false, false], &[0.0, 0.1]));
        assert!(!open.is_sure());
    }

    #[test]
    fn a_gap_before_a_digit_in_a_coarse_picture_can_hide_a_point() {
        let signs: Vec<Sign> = "R25".chars().map(|c| sign(c, true, &[])).collect();
        let mut row = said(&signs, &[false, true, false], &[0.0, 0.6, 0.4]);
        assert!(
            claim(&row).doubts().is_empty(),
            "a fine picture shows its points"
        );
        row.faint = true;
        let faint = claim(&row);
        assert_eq!(faint.value().letters, "R 25");
        assert_eq!(faint.others()[0].letters, "R.2.5");
        assert_eq!(faint.margin(), Margin::Narrow);
        assert!(faint.doubts().contains(&Doubt::Point));
        let signs: Vec<Sign> = "2.5".chars().map(|c| sign(c, true, &[])).collect();
        let mut row = said(&signs, &[false; 3], &[0.0, 0.1, 0.4]);
        row.faint = true;
        assert!(claim(&row).doubts().is_empty(), "the point is there");
    }

    #[test]
    fn a_blank_between_two_digits_can_be_none() {
        let signs: Vec<Sign> = "34".chars().map(|c| sign(c, true, &[])).collect();
        let loose = claim(&said(&signs, &[false, true], &[0.0, 0.5]));
        assert_eq!(loose.value().letters, "3 4");
        assert_eq!(loose.margin(), Margin::Narrow);
        assert_eq!(loose.others()[0].letters, "34");
        let two = claim(&said(&signs, &[false, true], &[0.0, 1.2]));
        assert!(two.others().is_empty() && two.margin() != Margin::Narrow);
    }

    #[test]
    fn an_open_gap_at_a_point_can_be_a_blank_or_none() {
        let signs: Vec<Sign> = "1.6H".chars().map(|c| sign(c, true, &[])).collect();
        let other = |breaks: &[bool]| {
            let mut row = said(&signs, breaks, &[0.0, 0.1, 0.5, 0.5]);
            row.open = &[false, false, true, false];
            let claim = claim(&row);
            assert_eq!(claim.margin(), Margin::Narrow);
            [claim.value(), &claim.others()[0]].map(|t| t.letters.clone())
        };
        assert_eq!(other(&[false, false, true, true]), ["1. 6 H", "1.6 H"]);
        assert_eq!(other(&[false, false, false, true]), ["1.6 H", "1. 6 H"]);
    }

    #[test]
    fn where_the_old_reading_is_another_one_neither_is_sure() {
        let signs: Vec<Sign> = "5.75".chars().map(|c| sign(c, true, &[])).collect();
        let (one, two) = ([false; 4], [false, true, false, false]);
        let read = |breaks: &[bool], old: &[bool], cut: bool| {
            let mut row = said(&signs, breaks, &[0.0, 0.3, 0.3, 0.1]);
            (row.old, row.cut) = (old, cut);
            claim(&row)
        };
        for (now, old, text, other) in
            [(&one, &two, "5.75", "5 .75"), (&two, &one, "5 .75", "5.75")]
        {
            let claim = read(now, old, false);
            assert_eq!(claim.value().letters, text);
            assert_eq!(claim.others()[0].letters, other);
            assert!(!claim.is_sure(), "{text}");
        }
        assert!(read(&one, &one, false).is_sure(), "both say 5.75");
        assert!(!read(&two, &two, true).is_sure(), "two rows in one");
    }

    #[test]
    fn a_number_with_lower_digits_at_its_end_can_be_a_size_and_its_limit() {
        let signs: Vec<Sign> = "250".chars().map(|c| sign(c, true, &[])).collect();
        let mut row = said(&signs, &[false; 3], &[0.0, 0.2, 0.2]);
        row.tall = &[7.0, 7.1, 5.0];
        let low = claim(&row);
        assert_eq!(low.value().letters, "250");
        assert_eq!(low.others()[0].letters, "25 0");
        assert!(!low.is_sure());
        row.tall = &[7.0, 7.1, 6.9];
        assert!(claim(&row).is_sure());
    }

    #[test]
    fn a_one_close_at_a_three_can_be_a_b_of_a_stencil() {
        let signs: Vec<Sign> = "213".chars().map(|c| sign(c, true, &[])).collect();
        let close = claim(&said(&signs, &[false; 3], &[0.0, 0.2, 0.05]));
        assert_eq!(close.margin(), Margin::Narrow);
        assert_eq!(close.others()[0].letters, "2B");
        let number = claim(&said(&signs, &[false; 3], &[0.0, 0.2, 0.2]));
        assert!(number.others().is_empty());
    }

    #[test]
    fn a_ring_a_line_and_the_other_end_are_doubts() {
        let signs = [sign('M', true, &[])];
        let mut row = said(&signs, &[false], &[0.0]);
        (row.framed, row.crossed, row.other) = (true, true, Some("W".to_string()));
        let all = claim(&row);
        let has = |d: Doubt| all.doubts().contains(&d);
        assert!(has(Doubt::Framed) && has(Doubt::Crossed) && has(Doubt::Turned));
        assert_eq!(all.others()[0].letters, "W");
    }
}
