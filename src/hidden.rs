//! Ink of a picture that stands in the row of a text and is in no text: a sign that a line of the drawing runs through hangs together
//! with that line, and is no piece of its own. So the picture itself is asked, and not its pieces. A point or a slim 1 is no wider than
//! the line that hides it, and without it a size is ten to a thousand times too large. So one rule (`Place`) asks for such a sign at
//! each place where the text could go on: before its number, between two signs, such as an Ø and its digits, and behind the last one.
//! Provenance: original code.

use std::collections::BTreeMap;

use crate::blobs::{Blob, hung};
use crate::frame::{Lines, Span};
use crate::ink::Picture;
use crate::paint::Map;
use crate::read::Found;
use crate::row::Row;
use crate::sheet::Sheet;

/// So far behind the ends of a text, in heights of its capital, ink is looked for: where the next sign of the row can stand, and
/// as much of it as tells it from a line.
const FAR: f64 = 0.9;
/// The next sign of a row begins at most so far behind the one before it, in the same measure; the blank before a word is wider.
const NEXT: f64 = 0.55;
/// Ink is a sign, with or without a line, where it takes this part of a capital along the row and the second part of it from head to
/// foot. A line across the row is slimmer, and one along it is lower.
const SIGN: [f64; 2] = [0.3, 0.4];

/// In most fonts at most this much room lies between a number and the point, the minus or the 1 before it, and at a 1 as much more as
/// the second number: it is slimmer than its room. Any ink there can hold such a sign when it comes down into the third part of a
/// capital above the feet of the row, or when it is higher than the fourth. Only the end of a level line at half height is neither:
/// dimension lines end there, and a minus that lies along one is not found.
const CLOSE: f64 = 0.33;
const BESIDE_ONE: f64 = 0.08;
const FOOT: f64 = 0.3;
const THICK: f64 = 0.25;
/// Behind a number only a 1 can be lost that changes it, and a 1 is as high as the row, but for its ragged ends. So a line that ends
/// within the row, or stands only over or under its middle, hides none.
const WHOLE: f64 = 0.85;
/// In fonts whose signs are all as wide the point stands up to so far off. There a plain line says nothing: it is as wide at the foot
/// of the row as above. A sign on it makes it wider, and a corner ends it.
const OFF: f64 = 0.65;
/// What is no larger than this part of a capital, or than one pixel, is no sign and no difference: a speck of the paper, or the ragged
/// edge of a line. A point of two pixels is one in small letters.
const PLAIN: f64 = 0.05;
const PIXELS: f64 = 1.1;
/// So many slices of the row, from head to foot, are held against each other.
const SLICES: usize = 5;

/// What stands before a number and can come out as a text of its own, and how far before it at most, in heights of a capital: in a
/// typewriter font the point of `R.5` has as much room as a digit.
const PREFIXES: [&str; 8] = ["Ø", "R", "M", "±", "(", "SR", "CR", "SØ"];
const LEAD: f64 = 1.6;

/// What is known of a pixel: it is in no text, or in one that has a doubt, or in a sure one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Read {
    Not,
    Doubtful,
    Sure,
}

/// For each picture of a page, which of its pixels are in a text; and the pieces of each text that is only a prefix.
pub struct Hidden {
    read: BTreeMap<usize, Vec<Read>>,
    prefixes: Vec<Vec<usize>>,
}

impl Hidden {
    pub fn new(sheet: &Sheet, texts: &[Found]) -> Self {
        let mut all: BTreeMap<usize, Vec<Read>> = BTreeMap::new();
        for text in texts {
            let how = match text.claim.is_sure() {
                true => Read::Sure,
                false => Read::Doubtful,
            };
            for piece in &text.pieces {
                let Some((p, picture, blobs, blob)) = sheet.pictured(*piece) else {
                    continue;
                };
                let own = all
                    .entry(p)
                    .or_insert_with(|| vec![Read::Not; picture.w * picture.h]);
                // With the soft edge around it.
                for run in blobs.list.get(blob).iter().flat_map(|b| &b.runs) {
                    let (x0, x1) = ((run.x0 as usize).saturating_sub(1), run.x1 as usize + 1);
                    for y in (run.y as usize).saturating_sub(1)..=(run.y as usize + 1) {
                        if y < picture.h {
                            let row = y * picture.w;
                            let here = &mut own[row + x0..=row + x1.min(picture.w - 1)];
                            here.iter_mut().for_each(|pixel| *pixel = how.max(*pixel));
                        }
                    }
                }
            }
        }
        let prefix = |t: &&Found| PREFIXES.contains(&t.claim.value().letters.trim());
        let prefixes = texts.iter().filter(prefix).map(|t| t.pieces.clone());
        Self {
            read: all,
            prefixes: prefixes.collect(),
        }
    }

    /// Where the prefix of this text ends, when it is a text of its own on the same line.
    fn prefix(&self, sheet: &Sheet, row: &Row, from: f64) -> Option<f64> {
        let (lines, cap) = (&row.lines, row.lines.cap());
        let spans = self.prefixes.iter().map(|p| sheet.span(p, &row.frame));
        let mine = spans.filter(|s| {
            let middle = (s.v0 + s.v1) / 2.0;
            let lined = (lines.top..lines.base).contains(&middle) && s.high() < 2.0 * cap;
            lined && s.u1 < from && from - s.u1 < LEAD * cap
        });
        mine.map(|s| s.u1).reduce(f64::max)
    }

    /// Stands a sign at one of the ends of this text that is in no text, or can a slim one be lost in a line at one of its places?
    pub fn at(&self, sheet: &Sheet, text: &Found, row: &Row) -> bool {
        let Some((p, picture, blobs, _)) = text.pieces.iter().find_map(|i| sheet.pictured(*i))
        else {
            return false;
        };
        let Some(read) = self.read.get(&p) else {
            return false;
        };
        let (cap, own) = (row.lines.cap(), sheet.span(&text.pieces, &row.frame));
        let window = |u0: f64, u1: f64| Span { u0, u1, ..own };
        let map = Map(picture.to_page).followed_by(&row.frame.map());
        let is_ink = |pixel: usize| read[pixel] == Read::Not && blobs.inked(picture, pixel);
        let signs = |area: Span, wide: f64| {
            let all = ink_in(picture, &map, &area, &is_ink).into_iter();
            let near = |ink: &Span| -ink.shared(&own)[0] <= NEXT * cap;
            let mut some = all.filter(|ink| ink.wide() >= wide * cap && near(ink));
            some.any(|ink| ink.high() >= SIGN[1] * cap)
        };
        let ends = [
            window(own.u0 - FAR * cap, own.u0),
            window(own.u1, own.u1 + FAR * cap),
        ];
        // What is left of a line beside a number is often read as a text with a doubt, and that explains nothing.
        let is_open = |pixel: usize| read[pixel] < Read::Sure && blobs.inked(picture, pixel);
        let open = |area: &Span| ink_in(picture, &map, area, &is_open);
        let prefix = self.prefix(sheet, row, own.u0);
        let places = places(&text.claim.value().letters, &row.spans, prefix);
        let hides = |place: &Place| place.can_hide(&row.lines, picture.step(), &open);
        ends.into_iter().any(|end| signs(end, SIGN[0])) || places.iter().any(hides)
    }
}

/// Where a text could go on with a sign that is no wider than a line.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// Before the number that begins here, with a 1 or not. A line beside the number can stand there too.
    Before(f64, bool),
    /// Between two signs of a text, or a prefix and its number. No line beside a number stands there.
    Between(f64, f64),
    /// Behind the last sign, which ends here. A line beside the number can stand there too.
    Behind(f64),
}

/// All such places of a text. `spans`: the boxes of its signs; `prefix`: where the one ends that is a text of its own.
fn places(letters: &str, spans: &[Span], prefix: Option<f64>) -> Vec<Place> {
    let (Some(first), Some(last)) = (spans.first(), spans.last()) else {
        return Vec::new();
    };
    let letters = letters.trim();
    let number = letters.strip_prefix('.').unwrap_or(letters);
    let number = number.starts_with(|c: char| c.is_ascii_digit());
    let before = number.then(|| match prefix {
        Some(from) => Place::Between(from, first.u0),
        None => Place::Before(first.u0, letters.starts_with('1')),
    });
    // Behind a digit, and behind what a number follows: `M8X` of `M8X1`.
    let goes_on = |c: char| c.is_ascii_digit() || ".,-/±×xXØRM(".contains(c);
    let behind = letters.ends_with(goes_on).then_some(Place::Behind(last.u1));
    let gaps = spans
        .windows(2)
        .map(|two| Place::Between(two[0].u1, two[1].u0));
    before.into_iter().chain(gaps).chain(behind).collect()
}

impl Place {
    /// Can a slim sign be lost in the ink here? `open`: the boxes of the ink in a box of the row that no sure text explains.
    fn can_hide(&self, lines: &Lines, pixel: f64, open: &dyn Fn(&Span) -> Vec<Span>) -> bool {
        let cap = lines.cap();
        let least = (PLAIN * cap).max(PIXELS * pixel);
        let low = lines.base - FOOT * cap;
        let slim = |ink: &Span| {
            ink.wide().max(ink.high()) > least && (ink.v1 > low || ink.high() > THICK * cap)
        };
        let close = |u0: f64, u1: f64| {
            let (v0, v1) = (lines.top, lines.base);
            open(&Span { u0, u1, v0, v1 }).into_iter()
        };
        match *self {
            Place::Between(from, to) => close(from, to).any(|ink| slim(&ink)),
            // All of the ink that begins close enough: the head of a slanted 1 stands farther off than its foot.
            Place::Behind(at) => close(at, at + FAR * cap)
                .any(|ink| ink.u0 - at < (CLOSE + BESIDE_ONE) * cap && ink.high() > WHOLE * cap),
            Place::Before(at, one) => {
                let far = CLOSE + if one { BESIDE_ONE } else { 0.0 };
                close(at - far * cap, at).any(|ink| slim(&ink)) || is_uneven(at, lines, least, open)
            }
        }
    }
}

/// Farther before a number that begins at `at`: is the ink there wider at one height of the row than at another, and does it reach the
/// feet of the row? `least`: a difference that counts.
fn is_uneven(at: f64, lines: &Lines, least: f64, open: &dyn Fn(&Span) -> Vec<Span>) -> bool {
    let high = lines.cap() / SLICES as f64;
    let slice = |k: usize| Span {
        u0: at - OFF * lines.cap(),
        u1: at,
        v0: lines.top + k as f64 * high,
        v1: lines.top + (k + 1) as f64 * high,
    };
    let wides: Vec<f64> = (0..SLICES)
        .map(|k| open(&slice(k)))
        .map(|all| all.iter().fold(Span::NOTHING, |a, b| a.and(b)))
        .map(|all| all.wide().max(0.0))
        .collect();
    let slim = wides.iter().copied().fold(f64::MAX, f64::min);
    let wide = wides.iter().copied().fold(0.0, f64::max);
    let at_foot = wides.last().is_some_and(|wide| *wide > 0.0);
    at_foot && wide - slim > least
}

/// The boxes of the ink that hangs together within this box of a frame. `map`: from the picture into the frame.
fn ink_in(picture: &Picture, map: &Map, area: &Span, is_ink: &dyn Fn(usize) -> bool) -> Vec<Span> {
    let Some(back) = map.back().filter(|_| area.is_something()) else {
        return Vec::new();
    };
    let corners = [
        [area.u0, area.v0],
        [area.u1, area.v0],
        [area.u0, area.v1],
        [area.u1, area.v1],
    ];
    let on = corners
        .iter()
        .fold(Span::NOTHING, |all, c| all.with(back.of(*c), 0.0));
    let side = |from: f64, to: f64, most: usize| {
        let least = from.floor().clamp(0.0, most as f64) as usize;
        least..((to.ceil().max(-1.0) + 1.0) as usize).clamp(least, most)
    };
    let (xs, ys) = (side(on.u0, on.u1, picture.w), side(on.v0, on.v1, picture.h));
    let place = |x: usize, y: usize| map.of([(xs.start + x) as f64, (ys.start + y) as f64]);
    let inside = |i: usize| {
        let (x, y) = (i % xs.len(), i / xs.len());
        let [u, v] = place(x, y);
        let here = (area.u0..=area.u1).contains(&u) && (area.v0..=area.v1).contains(&v);
        here && is_ink((ys.start + y) * picture.w + xs.start + x)
    };
    let half = map.scale() / 2.0;
    let boxed = |blob: Blob| {
        let ends = blob.runs.iter().flat_map(|r| [[r.x0, r.y], [r.x1, r.y]]);
        ends.fold(Span::NOTHING, |all, [x, y]| {
            all.with(place(x as usize, y as usize), half)
        })
    };
    let found = hung(xs.len(), ys.len(), &inside);
    found.into_iter().map(boxed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{Frame, LEVEL, UPRIGHT};

    #[test]
    fn a_sign_on_a_line_is_wider_than_the_line() {
        // A line down the picture with the bar of a sign on it, and a line alone.
        let (w, h) = (40, 30);
        let ink = |i: usize| {
            let (x, y) = (i % w, i / w);
            x == 10 || (10..18).contains(&x) && y == 15 || x == 30
        };
        let picture = Picture {
            w,
            h,
            grey: vec![0; w * h],
            to_page: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        };
        let sizes = |frame: Frame, [u0, u1, v0, v1]: [f64; 4]| -> Vec<[i64; 2]> {
            let map = Map(picture.to_page).followed_by(&frame.map());
            let all = ink_in(&picture, &map, &Span { u0, u1, v0, v1 }, &ink);
            let size = |s: &Span| [s.wide().round() as i64, s.high().round() as i64];
            all.iter().map(size).collect()
        };
        assert_eq!(sizes(LEVEL, [5.0, 35.0, 10.0, 19.0]), [[8, 10], [1, 10]]);
        // The same place, read from the right of the sheet.
        let on_its_side = [-19.0, -10.0, 5.0, 35.0];
        assert_eq!(sizes(UPRIGHT, on_its_side), [[10, 8], [10, 1]]);
        assert!(sizes(LEVEL, [-90.0, -50.0, 10.0, 19.0]).is_empty());
        assert!(
            sizes(LEVEL, [18.0, 12.0, 10.0, 19.0]).is_empty(),
            "no room between two signs"
        );
    }

    /// Ink in boxes at a place of a row that stands between 0 and 10, as a picture of a tenth of a pixel gives them.
    fn hides(place: Place, ink: &[[f64; 4]]) -> bool {
        let lines = Lines {
            top: 0.0,
            base: 10.0,
            placed: true,
        };
        let open = |area: &Span| -> Vec<Span> {
            let cut = |[u0, u1, v0, v1]: &[f64; 4]| Span {
                u0: u0.max(area.u0),
                u1: u1.min(area.u1),
                v0: v0.max(area.v0),
                v1: v1.min(area.v1),
            };
            let all = ink.iter().map(cut);
            all.filter(|s| s.wide() > 0.0 && s.high() > 0.0).collect()
        };
        place.can_hide(&lines, 0.1, &open)
    }

    fn leads(ink: &[[f64; 4]]) -> bool {
        hides(Place::Before(0.0, false), ink)
    }

    #[test]
    fn a_line_at_the_place_of_the_point_can_hide_it() {
        assert!(!leads(&[]));
        assert!(leads(&[[-2.5, -1.8, -20.0, 30.0]]), "a line across the row");
        assert!(leads(&[[-90.0, -2.0, 9.0, 9.7]]), "one along its feet");
        assert!(
            leads(&[[-3.0, -2.3, -20.0, 5.0]]),
            "one that ends on a minus"
        );
        assert!(!leads(&[[-90.0, -2.0, 4.7, 5.4]]), "a dimension line");
        assert!(!leads(&[[-2.0, -1.6, 9.0, 9.4]]), "a speck");
        assert!(!leads(&[[-90.0, 90.0, 11.0, 11.7]]), "a line under the row");
    }

    #[test]
    fn between_two_signs_ink_at_the_feet_can_hide_a_point() {
        let gap = Place::Between(0.0, 8.0);
        assert!(!hides(gap, &[]));
        assert!(hides(gap, &[[4.0, 4.7, 9.0, 30.0]]), "a line from below");
        assert!(hides(gap, &[[4.0, 4.7, -20.0, 9.0]]), "one from above");
        assert!(!hides(gap, &[[4.0, 4.4, 9.0, 9.4]]), "a speck");
        assert!(!hides(gap, &[[-9.0, 20.0, 11.0, 11.7]]), "a line below");
        assert!(!hides(gap, &[[8.5, 9.2, -20.0, 30.0]]), "one farther on");
    }

    #[test]
    fn behind_a_number_a_line_as_high_as_the_row_can_hide_a_1() {
        let end = Place::Behind(0.0);
        assert!(hides(end, &[[3.0, 3.7, -20.0, 30.0]]), "across the row");
        assert!(hides(end, &[[3.0, 3.7, 0.5, 30.0]]), "it ends with the 1");
        assert!(!hides(end, &[[3.0, 3.7, 5.0, 30.0]]), "it ends in the row");
        assert!(!hides(end, &[[1.0, 90.0, 4.7, 5.4]]), "a dimension line");
        assert!(!hides(end, &[[4.5, 5.2, -20.0, 30.0]]), "too far off");
    }

    #[test]
    fn a_text_can_go_on_at_its_ends_and_between_its_signs() {
        let span = |u0: f64| Span {
            u0,
            u1: u0 + 5.0,
            v0: 0.0,
            v1: 10.0,
        };
        let two = [span(0.0), span(7.0)];
        let (gap, end) = (Place::Between(5.0, 7.0), Place::Behind(12.0));
        assert_eq!(places("R5", &two, None), [gap, end]);
        assert_eq!(places("5)", &two, None), [Place::Before(0.0, false), gap]);
        let after_one = [Place::Before(0.0, true), gap, end];
        assert_eq!(places("1X", &two, None), after_one, "1X.5");
        let after_prefix = [Place::Between(-9.0, 0.0), gap, end];
        assert_eq!(places("25", &two, Some(-9.0)), after_prefix, "R and 25");
        assert_eq!(places("IN", &two, None), [gap], "a word");
        assert!(places("", &[], None).is_empty());
    }

    #[test]
    fn farther_off_a_plain_line_hides_nothing_that_can_be_seen() {
        let line = [-5.5, -4.8, -20.0, 30.0];
        assert!(!leads(&[line]));
        assert!(leads(&[line, [-6.0, -4.2, 8.5, 10.0]]), "a point on it");
        assert!(leads(&[line, [-7.0, -5.5, 0.5, 2.0]]), "the flag of a 1");
        assert!(leads(&[[-5.5, -4.8, 9.0, 30.0]]), "a corner at the point");
        assert!(
            !leads(&[[-5.5, -4.8, -20.0, 5.0]]),
            "it ends above the feet"
        );
        assert!(!leads(&[[-7.5, -6.8, 9.0, 30.0]]), "too far off");
    }
}
