//! From the ink of a page to its texts: pieces, rows, each sign by two witnesses, the rules of the row, and one claim for
//! each row with what else it can say and what is doubtful about it. Texts that the PDF names go through as they are.
//! Provenance: original code. That a row is tried from its other end when it cannot be read follows rule 10 of
//! `docs/standards/RULES.md` (branch `issue-301-rules`): level first, then from the right, and a mark where both read.

use crate::claim::{Said, claim};
use crate::doubt::Doubt;
use crate::frame::{LEVEL, Lines, Span, UPRIGHT};
use crate::ink::{Named, Page, Refusal};
use crate::judge::{Judge, Sign, Way};
use crate::kept::Kept;
use crate::line::{breaks, letters, says_nothing};
use crate::net::{NONE, Net};
use crate::rows::{Lead, Row, rows};
use crate::settle::settle;
use crate::sheet::Sheet;
use crate::signs::{plain, small};
use pdf2sc_sheet::{Area, Claim, Slice, Text};

static LETTERS: &[u8] = include_bytes!("letters.bin");
static EXAMPLES: &[u8] = include_bytes!("examples.bin");

/// Pixels: a capital that is lower in a picture is too coarse to be read surely.
const COARSE: f64 = 7.0;
/// Pixels: where a capital is lower than this, a point is three pixels or fewer and can be lost as dust.
const FAINT: f64 = 24.0;

/// Ink that was not read counts for the text beside it when it is at most this far away and at most this large, in
/// heights of a capital of the text.
const NEAR: f64 = 0.5;
const HIGH: f64 = 2.2;

/// Why a row is not handed on: a bare line of the drawing, or a shape that says nothing, with where it is.
enum Left {
    Line,
    /// The row and the small marks that were put to it are to be read apart.
    Apart,
    Shape(Area),
}

pub struct Reader {
    judge: Judge,
}

/// One text with where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub claim: Claim<Text, Doubt>,
    /// By how many degrees the row is turned against the clock: 0 is level, 90 is read from the right of the sheet.
    pub turned: f64,
    /// The PDF named these letters: nothing was read.
    pub named: bool,
}

pub struct Read {
    pub texts: Vec<Found>,
    /// How much ink of the page was not looked at as letters: lines of the drawing, and rows that say nothing.
    pub left: usize,
}

/// A row as it was read one way.
struct Line {
    signs: Vec<Sign>,
    breaks: Vec<bool>,
    /// In a picture: how many pixels high a capital of the row is.
    pixels: Option<f64>,
}

impl Line {
    fn is_sure(&self) -> bool {
        self.signs
            .iter()
            .all(|s| s.sure && !s.open && s.letter != NONE)
    }

    fn letters(&self) -> String {
        letters(&self.signs, &self.breaks).0
    }
}

fn on_its_head(row: &Row) -> Row {
    let turn = |s: &Span| Span {
        u0: -s.u1,
        u1: -s.u0,
        v0: -s.v1,
        v1: -s.v0,
    };
    let lines = Lines {
        top: -row.lines.base,
        base: -row.lines.top,
        placed: row.lines.placed,
    };
    Row {
        frame: row.frame.on_its_head(),
        lines,
        signs: row.signs.iter().rev().cloned().collect(),
        rings: row.rings.iter().rev().cloned().collect(),
        spans: row.spans.iter().rev().map(turn).collect(),
        ..row.clone()
    }
}

/// A sign alone, turned on by a quarter.
fn on_its_side(sheet: &Sheet, row: &Row, degrees: f64) -> Row {
    let frame = row.frame.turn(degrees);
    let all: Vec<usize> = row.signs.iter().flatten().copied().collect();
    let span = sheet.span(&all, &frame);
    let whole = sheet.span(&row.pieces(), &frame);
    let top = span.v1 - row.lines.cap().max(span.high());
    let lines = Lines {
        top,
        base: span.v1,
        placed: false,
    };
    Row {
        frame,
        lines,
        signs: row.signs.clone(),
        rings: row.rings.clone(),
        spans: vec![whole],
        ..row.clone()
    }
}

/// What a named text says about a sign that stands alone beside it: which way it is read, and how high a capital is.
/// Its box is the box of its capitals.
pub fn lead(named: &Named) -> Lead {
    let a = named.area;
    let area = Span {
        u0: a.left,
        u1: a.right,
        v0: a.top,
        v1: a.bottom,
    };
    let upright = area.high() > 1.3 * area.wide() && named.letters.chars().count() > 1;
    let (frame, thick) = if upright {
        (UPRIGHT, area.wide())
    } else {
        (LEVEL, area.high())
    };
    Lead {
        area,
        frame,
        cap: thick,
    }
}

impl Reader {
    /// With the numbers that this crate was built with. None: they are broken, which a test of this crate would have found.
    pub fn new() -> Option<Self> {
        Some(Self::with(
            Net::from_bytes(LETTERS)?,
            Kept::from_bytes(EXAMPLES)?,
            Way::Both,
        ))
    }

    pub fn with(net: Net, kept: Kept, way: Way) -> Self {
        Self {
            judge: Judge { net, kept, way },
        }
    }

    /// The same reader with other witnesses: for the trial that chose the way.
    pub fn on(mut self, way: Way) -> Self {
        self.judge.way = way;
        self
    }

    fn line(&self, sheet: &Sheet, row: &Row) -> Line {
        let mut pixels: Option<f64> = None;
        let unknown = Sign {
            letter: NONE,
            alts: Vec::new(),
            sure: false,
            open: false,
            bare: false,
            nothing: false,
        };
        let mut signs: Vec<Sign> = Vec::new();
        for which in &row.signs {
            let seen = sheet.seen(which, &row.frame, &row.lines);
            let high = seen.and_then(|(_, high)| high);
            pixels = high.map(|h| pixels.map_or(h, |p| p.min(h))).or(pixels);
            signs.push(seen.map_or(unknown.clone(), |(input, _)| self.judge.sign(&input)));
        }
        // With a ring around it a bar is no line of the drawing.
        for (sign, _) in signs
            .iter_mut()
            .zip(&row.rings)
            .filter(|(_, r)| !r.is_empty())
        {
            sign.bare = false;
        }
        let breaks = breaks(&row.spans, &row.lines);
        let cap = row.lines.cap().max(f64::MIN_POSITIVE);
        let tall: Vec<f64> = match row.lines.placed {
            true => row.spans.iter().map(|s| s.high() / cap).collect(),
            false => Vec::new(),
        };
        settle(&mut signs, &breaks, &tall);
        Line {
            signs,
            breaks,
            pixels,
        }
    }

    /// `asked`: the one who asks says that this is writing, and how high.
    fn text(&self, sheet: &Sheet, row: &Row, asked: bool) -> Result<Found, Left> {
        let mut line = self.line(sheet, row);
        let mut frame = row.frame;
        let mut other: Option<String> = None;
        let alone = row.signs.len() == 1 && !row.lines.placed;
        let upright = (45.0..135.0).contains(&frame.turned().abs());
        if !line.is_sure() || (upright && !alone) {
            // From its other end; a sign alone that nothing leads also on each of its sides.
            let mut turned = vec![on_its_head(row)];
            if alone && (asked || !row.led) {
                turned.extend([90.0, -90.0].map(|by| on_its_side(sheet, row, by)));
            }
            let read = turned.iter().map(|row| (self.line(sheet, row), row.frame));
            let mut read = read.filter(|(l, _)| l.is_sure() && l.letters() != line.letters());
            if let Some((turned, way)) = read.next() {
                if line.is_sure() {
                    other = Some(turned.letters());
                } else {
                    other = Some(line.letters());
                    (line, frame) = (turned, way);
                }
            }
        }
        // Small marks were put to this row, and without them fewer than half of its signs are sure: it can be lines of
        // the drawing. The row and its marks are read apart.
        let guest = |pieces: &Vec<usize>| pieces.iter().any(|p| row.guests.contains(p));
        let hosts = line.signs.iter().zip(&row.signs).filter(|(_, p)| !guest(p));
        let (all, sure) = hosts.fold((0, 0), |(all, sure), (s, _)| {
            (all + 1, sure + usize::from(s.sure && !s.bare))
        });
        let framed = row.rings.iter().any(|r| !r.is_empty());
        if !row.guests.is_empty() && !framed && 2 * sure < all.max(1) {
            return Err(Left::Apart);
        }
        if alone && let [one] = line.signs.as_mut_slice() {
            // A stroke or a ring alone is a letter only where letters of its height are near; else it is a line.
            let high = row.spans[0].high().max(row.spans[0].wide()) / row.lines.cap();
            let fits = small(one.letter) || (0.7..1.3).contains(&high);
            if one.bare && !(asked || row.led && fits) {
                return Err(Left::Line);
            }
            // And a shape that drawings have everywhere is never sure without a row around it.
            one.sure &= !plain(one.letter) && !one.open;
        }
        // What stands beside a text is handed on, also when it is plain or not known: only bare lines are dropped there.
        // Elsewhere a row has to say something.
        let on_page = sheet.span(&row.pieces(), &LEVEL);
        let area = Area::of([on_page.u0, on_page.v0, on_page.u1, on_page.v1]);
        let bars = |all: &str| line.signs.iter().all(|s| s.bare && all.contains(s.letter));
        let nothing = line.signs.iter().all(|s| s.nothing);
        let (line_only, idle) = match (asked, alone && row.led, row.beside) {
            (true, _, _) => (false, nothing),
            (_, true, _) => (bars("Il/"), false),
            (_, _, true) => (bars("Il/-_"), nothing),
            _ => (bars("Il/-_.,'"), says_nothing(&line.signs)),
        };
        if line_only {
            return Err(Left::Line);
        }
        if idle {
            return Err(Left::Shape(area));
        }
        let cap = row.lines.cap().max(f64::MIN_POSITIVE);
        let gaps: Vec<f64> = std::iter::once(0.0)
            .chain(row.spans.windows(2).map(|w| (w[1].u0 - w[0].u1) / cap))
            .collect();
        // Read from its other end, the gaps stand in the other order: there no point is looked for.
        let same_end = frame == row.frame;
        let claim = claim(&Said {
            signs: &line.signs,
            breaks: &line.breaks,
            gaps: &gaps,
            area,
            other,
            coarse: line.pixels.is_some_and(|p| p < COARSE),
            faint: same_end && line.pixels.is_some_and(|p| p < FAINT),
            framed,
            crossed: row.crossed,
        });
        Ok(Found {
            claim,
            turned: frame.turned(),
            named: false,
        })
    }

    pub fn read(&self, page: &Page) -> Result<Read, Refusal> {
        let (sheet, large) = Sheet::of(page)?;
        let mut left = large;
        let leads: Vec<Lead> = page.named.iter().map(lead).collect();
        let found = rows(
            sheet.count(),
            &|which, frame| sheet.span(which, frame),
            page.cap,
            &leads,
        )?;
        let mut texts: Vec<Found> = Vec::new();
        for named in &page.named {
            let text = Text {
                letters: named.letters.clone(),
                area: named.area,
                alts: Vec::new(),
            };
            texts.push(Found {
                claim: Claim::only(text),
                turned: 0.0,
                named: true,
            });
        }
        let mut shapes: Vec<Area> = Vec::new();
        let mut caps: Vec<f64> = vec![0.0; texts.len()];
        let asked = page.cap.is_some();
        let mut rows_read = 0;
        let mut waiting = found;
        // Small marks that were put to a row which says nothing (lines of the drawing) are read by themselves: at most
        // three times, as each time fewer are left.
        for _ in 0..3 {
            let mut again: Vec<usize> = Vec::new();
            while let Some(row) = waiting.pop() {
                rows_read += 1;
                match self.text(&sheet, &row, asked) {
                    Ok(text) => {
                        texts.push(text);
                        caps.push(row.lines.cap());
                    }
                    Err(Left::Shape(area)) => shapes.push(area),
                    Err(Left::Line) => {}
                    Err(Left::Apart) => {
                        rows_read -= 1;
                        again.extend(&row.guests);
                        waiting.push(row.without_guests());
                    }
                }
            }
            if again.is_empty() {
                break;
            }
            let own = |which: &[usize]| -> Vec<usize> {
                which
                    .iter()
                    .filter_map(|i| again.get(*i).copied())
                    .collect()
            };
            let span = |which: &[usize], frame: &_| sheet.span(&own(which), frame);
            waiting = rows(again.len(), &span, page.cap, &leads)?;
            for row in waiting.iter_mut() {
                let all = row.signs.iter_mut().chain(row.rings.iter_mut());
                all.chain(std::iter::once(&mut row.guests))
                    .for_each(|sign| *sign = own(sign));
            }
        }
        left += rows_read + page.named.len() - texts.len();
        // Ink of the size of a sign that was not read and stands at a text that was: the text may go on in it.
        for (text, cap) in texts.iter_mut().zip(&caps).filter(|(t, _)| !t.named) {
            let own = text.claim.value().area;
            let at = |s: &&Area| {
                let size = (s.right - s.left).max(s.bottom - s.top);
                let apart = (s.left - own.right).max(own.left - s.right);
                let off = (s.top - own.bottom).max(own.top - s.bottom);
                (0.3 * cap..=HIGH * cap).contains(&size) && apart.max(off) <= NEAR * cap
            };
            if shapes.iter().any(|s| at(&s)) {
                text.claim.doubt(Slice::Letters, Doubt::Beside);
            }
        }
        Ok(Read { texts, left })
    }
}
