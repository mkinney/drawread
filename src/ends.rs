//! What a text that came out surely says from its other end, as a part of what "sure" means (`sure.rs`). `stands.rs` asks the rows of
//! the page which way a row stands while the page is read; this is asked at the end, and no answer hangs on it. The text gets its mark
//! and the other reading:
//! - **where it is a size both ways round** (6 and 9, 98 and 86), and nothing on the page says which: more of the other rows that
//!   read one way only, or the texts that the file names, have to stand as it does. The limits of a size say it too, as they stand
//!   behind it. So a 6 alone on its page has the mark, also level, and one beside a level 25 is taken level;
//! - **where it is no size itself,** but one from its other end, read surely or nearly: `LS` and 51, `(E6)` and (93);
//! - **where more of the other rows stand the other way,** and something can be read there; and where they say nothing and it does not
//!   stand as drawings are read (from below and from the right, ISO 129-1 and ASME Y14.5).
//!
//! A size is what `stands.rs` takes for one, and also one in brackets, with a decimal comma, as a fraction, as a range, or with □.
//! Provenance: original code.

use std::cell::OnceCell;

use crate::gap::Points;
use crate::line::letters;
use crate::net::NONE;
use crate::oneway::Line;
use crate::read::{Found, Reader};
use crate::row::{Lead, Row};
use crate::sheet::Sheet;
use crate::signs::digit_for;
use crate::stands;
use crate::turn::on_its_head;

/// The whole text is written as a size, in one of the ways in which drawings write it. `0` is none.
fn size(text: &str) -> bool {
    let inner = [('(', ')'), ('[', ']')];
    let inner = inner.map(|(a, b)| text.trim().strip_prefix(a)?.strip_suffix(b));
    let inner = inner.into_iter().flatten().next().unwrap_or(text);
    let plain = |c: char| match c {
        ',' => '.',
        '/' | '-' => 'X',
        '□' => 'R',
        _ => c,
    };
    let some = |t: &str| t.contains(|c: char| ('1'..='9').contains(&c));
    let plain: String = inner.chars().map(plain).collect();
    plain.split(['X', 'x', '±']).all(some) && stands::size(&plain)
}

/// Words that look like a size on their head, as `LE` is 37, are asked only where that size is sure: those that drawings have, and long
/// ones.
fn word(text: &str) -> bool {
    let letters = text.chars().all(char::is_alphabetic) && !text.contains('Ø');
    letters && (text.chars().count() > 3 || ["G", "LE", "EE", "SCS"].contains(&text))
}

/// A number of digits that are all digits on their head too.
fn turns(text: &str) -> bool {
    text.chars().all(|c| "01689.,".contains(c))
}

/// What a row says from its other end: the likeliest first, and then with the near candidates of each sign that is not sure there.
struct Back {
    readings: Vec<String>,
    sure: bool,
}

impl Back {
    fn of(line: &Line) -> Self {
        let mut near = line.signs.clone();
        for sign in near.iter_mut() {
            // A twin is a digit in a size (`Ml65`).
            let other = match digit_for(sign.letter) {
                Some(digit) => Some(digit),
                None => sign.alts.first().copied().filter(|_| !sign.sure),
            };
            sign.letter = other.unwrap_or(sign.letter);
        }
        let readings = vec![line.letters(), letters(&near, &line.breaks).0];
        let sure = line.is_sure();
        Self { readings, sure }
    }

    /// The reading that is a size. To a text without a digit `8` and `0` say nothing, as they look the same on their head.
    /// `NO` is the one word of drawings that is another word so.
    fn size(&self, own: &str) -> Option<&String> {
        let digits = own.contains(|c: char| c.is_ascii_digit());
        let turns = |c: char| c.is_ascii_digit() && (digits || !"08".contains(c));
        // And a word is asked about what is read, and not about what nearly is.
        let near = if digits { 2 } else { 1 };
        let mut sizes = self.readings.iter().take(near).filter(|r| size(r));
        let no = self.readings.first().filter(|r| *r == "NO");
        sizes.find(|r| r.contains(turns)).or(no)
    }
}

/// Marks each row that can stand the other way round. `leads`: the texts that the file names, which stand as it says. `back`: what a
/// row says from its other end.
fn marked(texts: &mut [Found], leads: &[Lead], back: &dyn Fn(&Row) -> Back) {
    let along = |way: f64, own: f64| (way - own).to_radians().cos();
    let named: Vec<f64> = leads.iter().map(|l| l.frame.turned()).collect();
    let rows = texts
        .iter()
        .map(|t| Some((t.row.as_ref()?, OnceCell::new())));
    let rows: Vec<Option<(&Row, OnceCell<Back>)>> = rows.collect();
    let other = |i: usize| {
        let (row, said) = rows[i].as_ref()?;
        Some(said.get_or_init(|| back(row)))
    };
    // Which way the others stand: more of them as this one, or against it. One sign alone does not say it, and a row does not speak
    // for itself.
    let stand = |own: usize, turned: f64| {
        let speaks = |i: &usize| {
            let long = rows[*i].as_ref().is_some_and(|r| r.0.signs.len() > 1);
            *i != own && long && other(*i).is_some_and(|back| !back.sure)
        };
        let ways = (0..rows.len()).filter(speaks).map(|i| texts[i].turned);
        let ways = ways.chain(named.iter().copied());
        let ways = ways.map(|way| along(way, turned));
        ways.fold(0, |sum: i32, a| sum + (a > 0.5) as i32 - (a < -0.5) as i32)
    };
    let paired = |i: usize| rows[i].as_ref().is_some_and(|r| r.0.paired);
    let mut asked: Vec<(usize, String)> = Vec::new();
    for (i, text) in texts.iter().enumerate() {
        let Some(other) = other(i).filter(|_| text.claim.is_sure()) else {
            continue;
        };
        let own = &text.claim.value().letters;
        let away = !(-45.5..=135.5).contains(&text.turned);
        let open = !size(own);
        let first = other.readings.first().filter(|first| *first != own);
        let surely = first.filter(|_| other.sure);
        let sized = other.size(own).filter(|sized| *sized != own);
        let form = sized.filter(|_| open && (other.sure || !word(own)));
        let both = sized.filter(|sized| !open && (other.sure || turns(own) && turns(sized)));
        let asks = form.or_else(|| match stand(i, text.turned) {
            0 => both.filter(|_| !paired(i)).or(surely.filter(|_| away)),
            1.. => None,
            // What can be read there is enough: a number, or anything where this is no size.
            _ => surely.or(first.filter(|f| match open {
                true => !f.contains(NONE),
                false => f.chars().all(|c| c.is_ascii_digit() || ".,".contains(c)),
            })),
        });
        asked.extend(asks.map(|other| (i, other.clone())));
    }
    for (i, other) in asked {
        texts[i].claim.turned(other);
    }
}

impl Reader {
    /// `marked` for the texts of a page.
    pub(crate) fn ask_other_ends(
        &self,
        sheet: &Sheet,
        texts: &mut [Found],
        leads: &[Lead],
        points: &Points,
    ) {
        marked(texts, leads, &|row| {
            Back::of(&self.line(sheet, &on_its_head(row), points))
        });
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

    fn says(readings: [&str; 2], sure: bool) -> Back {
        let readings = readings.map(str::to_string).to_vec();
        Back { readings, sure }
    }

    /// The other reading that `letters`, turned so, is given beside these rows that read one way only.
    fn asked(
        letters: &str,
        back: &dyn Fn() -> Back,
        turned: f64,
        beside: &[f64],
    ) -> Option<String> {
        let mut texts = vec![text(letters, turned, 0.0)];
        texts.extend(beside.iter().map(|t| text("25", *t, 9.0)));
        let back = |row: &Row| match row.lines.top == 0.0 {
            true => back(),
            false => says(["SZ", "SZ"], false),
        };
        marked(&mut texts, &[], &back);
        let claim = &texts[0].claim;
        assert_eq!(claim.is_sure(), claim.others().is_empty());
        claim.others().first().map(|o| o.letters.clone())
    }

    /// The same, where the other end is read surely.
    fn other(letters: &str, back: &str, turned: f64, beside: &[f64]) -> Option<String> {
        asked(letters, &|| says([back, back], true), turned, beside)
    }

    #[test]
    fn a_number_that_is_another_one_on_its_head_needs_a_witness() {
        for way in [0.0, 30.0, 90.0, 180.0, -90.0] {
            for (beside, asks) in [
                (&[][..], true),
                (&[way + 180.0], true),
                (&[way, way + 180.0], true),
                (&[way], false),
                (&[way, way, way + 180.0], false),
            ] {
                let got = other("66", "99", way, beside);
                assert_eq!(got.is_some(), asks, "{way} {beside:?}");
            }
        }
        // Not sure from there, but all of its digits turn.
        let near = || says(["9", "9"], false);
        assert_eq!(asked("6", &near, 0.0, &[]).as_deref(), Some("9"));
        let near = || says(["52", "52"], false);
        assert_eq!(asked("25", &near, 0.0, &[]), None);
    }

    #[test]
    fn the_limits_of_a_size_say_which_way_it_stands() {
        let mut texts = vec![text("9", 0.0, 0.0)];
        texts[0].row.as_mut().unwrap().paired = true;
        marked(&mut texts, &[], &|_| says(["6", "6"], true));
        assert!(texts[0].claim.is_sure());
    }

    #[test]
    fn the_other_texts_of_the_page_say_which_way_it_stands() {
        assert_eq!(other("NO", "ON", 0.0, &[180.0]).as_deref(), Some("ON"));
        assert_eq!(other("NO", "ON", 180.0, &[180.0, 175.0, 0.0]), None);
        // A text across it says nothing, and then it has to stand as drawings are read.
        assert_eq!(other("NO", "ON", 0.0, &[90.0, -90.0]), None);
        assert_eq!(other("NO", "ON", 180.0, &[]).as_deref(), Some("ON"));
        // Against the others it is enough that something can be read.
        let near = || says(["LL", "LL"], false);
        assert_eq!(asked("77", &near, 0.0, &[180.0]), None);
        assert_eq!(asked("LL", &near, 0.0, &[180.0]), None);
        let near = || says(["77", "77"], false);
        assert_eq!(asked("LL", &near, 0.0, &[180.0]).as_deref(), Some("77"));
    }

    #[test]
    fn a_text_that_is_a_size_only_on_its_head_is_asked() {
        for (text, back) in [
            ("96↧", "196"),
            ("E6", "93"),
            ("(E6)", "(93)"),
            ("°89", "68°"),
            ("086", "98°"),
            ("ESØ", "Ø53"),
            ("S91W", "M165"),
            ("LS", "51"),
            ("9'L", "1,6"),
        ] {
            for beside in [&[][..], &[0.0]] {
                assert_eq!(other(text, back, 0.0, beside).as_deref(), Some(back));
                assert_eq!(other(back, text, 0.0, beside), None, "{back}");
            }
        }
    }

    #[test]
    fn a_word_is_asked_only_where_its_other_end_is_sure() {
        let near = || says(["37", "37"], false);
        assert_eq!(asked("LE", &near, 0.0, &[]), None);
        assert_eq!(other("LE", "37", 0.0, &[]).as_deref(), Some("37"));
        // On its head 8 is 8 and 0 is 0: that says nothing about letters.
        assert_eq!(other("BO", "80", 0.0, &[]), None);
    }

    #[test]
    fn what_a_size_is() {
        for text in [
            "4X Ø.281",
            "M8X1.25",
            "1.5±0.2",
            "0.5",
            "1,6",
            "(93)",
            "3/8",
            "93-96",
            "□93",
        ] {
            assert!(size(text), "{text}");
        }
        for text in ["", "NO", "5.", "2X", "Ø", "086", "0", "(93"] {
            assert!(!size(text), "{text}");
        }
    }
}
