//! Which way a row stands, where the same ink is a good text both ways round (6 and 9, 196 and 961): the rows of the page that
//! read one way only answer it, then the way in which drawings are read (from below and from the right, ISO 129-1 and
//! ASME Y14.5). Where none of them does, the row gets its mark and the other reading.
//! A row that reads surely both ways round, and is neither a size nor a word this way but a plain size from its other end, gets the
//! mark however the others stand. A plain size is a number (`12`, `.5`, `0.25`, not `086`) with at most one of Ø, R, M, SR, SØ and
//! CR before it and at most one of °, " and ' behind it, or several of these with X or ± between them, as with a count
//! (`4X Ø.281`). A size written in another way, such as in brackets, with a decimal comma or as a fraction, gets no mark by its
//! form: `(93)` on its head can come out as a sure `(E6)` (#35).
//! Provenance: original code.

use std::cell::OnceCell;
use std::cmp::Ordering;

use crate::doubt::Doubt;
use crate::gap::Points;
use crate::read::{Found, Reader};
use crate::row::{Lead, Row};
use crate::sheet::Sheet;
use crate::turn::on_its_head;

/// A number as a size has it: `12`, `.5`, `0.25`, and not `086`.
fn number(text: &str) -> bool {
    let (whole, part) = text.split_once('.').unwrap_or((text, "0"));
    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    let padded = whole.len() > 1 && whole.starts_with('0');
    !text.is_empty() && digits(whole) && digits(part) && !part.is_empty() && !padded
}

/// The whole text is written as a size: a count, what stands before a number, the number, and what stands behind it.
fn size(text: &str) -> bool {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let text = text.to_uppercase();
    let one = |t: &str| {
        let heads = ["SR", "CR", "SØ", "Ø", "R", "M"];
        let t = heads.iter().find_map(|h| t.strip_prefix(h)).unwrap_or(t);
        number(t.strip_suffix(['°', '"', '\'']).unwrap_or(t))
    };
    text.split(['X', '±']).all(one)
}

/// Letters alone: `LE` is 37 on its head, and a word that is read from below all the same.
fn word(text: &str) -> bool {
    let letter = |c: char| c.is_alphabetic() && c != 'Ø' || c.is_whitespace();
    text.chars().all(letter)
}

/// Marks each row that can stand the other way round. `leads`: the texts that the file names, which stand as it says. `back`:
/// what a row says from its other end, where that is sure. It costs as much as the first reading, so it is asked only where
/// it can count.
pub fn marked(texts: &mut [Found], leads: &[Lead], back: &dyn Fn(&Row) -> Option<String>) {
    let along = |way: f64, own: f64| (way - own).to_radians().cos();
    let named: Vec<f64> = leads.iter().map(|l| l.frame.turned()).collect();
    // One sign alone does not say which way the others stand.
    let rows = texts
        .iter()
        .filter_map(|t| Some((t.turned, t.row.as_ref()?)));
    let rows = rows.filter(|(_, row)| row.signs.len() > 1);
    let rows: Vec<(f64, &Row, OnceCell<bool>)> =
        rows.map(|(way, row)| (way, row, OnceCell::new())).collect();
    let mut asked: Vec<(usize, String)> = Vec::new();
    for (i, text) in texts.iter().enumerate() {
        let Some(row) = &text.row else {
            continue;
        };
        let own = &text.claim.value().letters;
        let away = !(-45.5..=135.5).contains(&text.turned);
        let open = !size(own) && !word(own);
        let mut ways = named.iter().copied().chain(rows.iter().map(|r| r.0));
        let opposed = ways.any(|way| along(way, text.turned) < -0.5);
        let known = text.claim.doubts().contains(&Doubt::Turned);
        if known || !(away || open || opposed) {
            continue;
        }
        let Some(other) = back(row).filter(|other| other != own) else {
            continue;
        };
        let one_way = |r: &&(f64, &Row, OnceCell<bool>)| *r.2.get_or_init(|| back(r.1).is_none());
        let sure = rows.iter().filter(one_way).map(|r| r.0);
        let sure: Vec<f64> = sure.chain(named.iter().copied()).collect();
        let count = |so: &dyn Fn(f64) -> bool| {
            let all = sure.iter().map(|way| along(*way, text.turned));
            all.filter(|a| so(*a)).count()
        };
        let asks = match count(&|a| a > 0.5).cmp(&count(&|a| a < -0.5)) {
            // That the others stand so makes `96↧` no size.
            Ordering::Greater => open && size(&other),
            Ordering::Less => true,
            Ordering::Equal => away || open && size(&other),
        };
        if asks {
            asked.push((i, other));
        }
    }
    for (i, other) in asked {
        texts[i].claim.turned(other);
    }
}

impl Reader {
    /// `marked` for the texts of a page.
    pub(crate) fn stand(
        &self,
        sheet: &Sheet,
        texts: &mut [Found],
        leads: &[Lead],
        points: &Points,
    ) {
        marked(texts, leads, &|row| self.back(sheet, row, points));
    }

    /// What a row says from its other end, where that is sure. Where its point joins a number from there, `points` knows it, and
    /// `twice.rs` holds the page against the old way. No page is known on which the old way would make a difference here.
    fn back(&self, sheet: &Sheet, row: &Row, points: &Points) -> Option<String> {
        let line = self.line(sheet, &on_its_head(row), points);
        line.is_sure().then(|| line.letters())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{LEVEL, Lines, Span};
    use crate::seam::{Area, Claim, Written};

    /// A text with its row; where the line of the row stands names it for `back`.
    fn text(letters: &str, turned: f64, name: f64) -> Found {
        let value = Written {
            letters: letters.to_string(),
            area: Area::of([0.0; 4]),
            alts: Vec::new(),
        };
        let lines = Lines {
            top: name,
            base: name + 1.0,
            placed: true,
        };
        let count = letters.chars().count();
        let row = Row {
            frame: LEVEL,
            lines,
            signs: vec![Vec::new(); count],
            rings: vec![Vec::new(); count],
            spans: vec![Span::NOTHING; count],
            led: true,
            beside: false,
            crossed: false,
            guests: Vec::new(),
            aslant: false,
            agree: false,
            torn: false,
            limit: None,
            paired: false,
        };
        Found {
            claim: Claim::only(value),
            turned,
            named: false,
            unread: Vec::new(),
            wide: Vec::new(),
            row: Some(row),
            pieces: Vec::new(),
            limit: None,
            aslant: false,
            agree: false,
        }
    }

    /// The other reading that `letters`, turned so, is given beside these rows that read one way only.
    fn other(letters: &str, back: &str, turned: f64, beside: &[f64]) -> Option<String> {
        let mut texts = vec![text(letters, turned, 0.0)];
        texts.extend(beside.iter().map(|t| text("25", *t, 9.0)));
        let back = |row: &Row| (row.lines.top == 0.0).then(|| back.to_string());
        marked(&mut texts, &[], &back);
        let claim = &texts[0].claim;
        assert_eq!(claim.is_sure(), claim.others().is_empty());
        claim.others().first().map(|o| o.letters.clone())
    }

    #[test]
    fn a_six_is_sure_from_below_and_from_the_right_and_not_on_its_head() {
        for way in [0.0, 30.0, -30.0, 90.0] {
            assert_eq!(other("6", "9", way, &[]), None, "{way}");
        }
        for way in [180.0, 170.0, -90.0] {
            assert_eq!(other("6", "9", way, &[]).as_deref(), Some("9"), "{way}");
        }
    }

    #[test]
    fn the_other_texts_of_the_page_say_which_way_it_stands() {
        assert_eq!(other("66", "99", 0.0, &[180.0]).as_deref(), Some("99"));
        assert_eq!(other("66", "99", 180.0, &[180.0, 175.0, 0.0]), None);
        // A text across it says nothing.
        assert_eq!(other("66", "99", 0.0, &[90.0, -90.0]), None);
    }

    #[test]
    fn a_level_text_beside_it_makes_no_size_of_what_is_none() {
        for (text, back) in [("96↧", "196"), ("E6", "93")] {
            assert_eq!(other(text, back, 0.0, &[0.0]).as_deref(), Some(back));
            assert_eq!(other(back, text, 0.0, &[0.0]), None);
        }
        assert_eq!(other("LE", "37", 0.0, &[0.0]), None, "a word");
    }

    #[test]
    fn a_text_that_is_a_size_only_on_its_head_is_asked() {
        for (text, back) in [
            ("96↧", "196"),
            ("E6", "93"),
            ("°89", "68°"),
            ("086", "98°"),
            ("ESØ", "Ø53"),
            ("S91W", "M165"),
        ] {
            assert_eq!(other(text, back, 0.0, &[]).as_deref(), Some(back));
            assert_eq!(other(back, text, 0.0, &[]), None);
        }
        assert_eq!(other("LE", "37", 0.0, &[]), None, "a word");
        assert!(size("4X Ø.281") && size("M8X1.25") && size("1.5±0.2") && size("0.5"));
        assert!(!size("") && !size("NO") && !size("5.") && !size("2X") && !size("Ø"));
    }
}
