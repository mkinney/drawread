//! A page with its pieces of ink: where a sign made of some pieces lies in a row, and its small picture, whichever of the
//! three forms its ink has.
//! Provenance: original code.

use crate::blobs::Blobs;
use crate::company::{darks, faded, other_ink};
use crate::frame::{Frame, LEVEL, Lines, Span};
use crate::ink::{Page, Refusal};
use crate::look::Ink;
use crate::net::INPUT;
use crate::once::Once;
use crate::pieces::{Piece, Pieces, largest, span};
use crate::seam::Point;
use crate::through::Through;
use std::collections::BTreeMap;

/// So much of a row, in heights of a capital, may a line touch at its heads and feet without running through it.
const TRIM: f64 = 0.12;

pub struct Sheet<'a> {
    page: &'a Page,
    blobs: Vec<Blobs>,
    pieces: Vec<Piece>,
    lines: Through,
    /// What the witnesses said of the signs of this page.
    pub once: Once,
}

impl<'a> Sheet<'a> {
    /// The page with its pieces, and how much of its ink is too large for a letter.
    pub fn of(page: &'a Page) -> Result<(Self, usize), Refusal> {
        page.check()?;
        let blobs: Vec<Blobs> = page
            .pictures
            .iter()
            .map(|p| Blobs::of(p, largest(page), page.cap.or(page.usual)))
            .collect();
        let pieces = Pieces::of(page, &blobs)?;
        Ok((
            Self {
                page,
                blobs,
                lines: Through::new(page, &pieces.lines),
                pieces: pieces.list,
                once: Once::default(),
            },
            pieces.large,
        ))
    }

    /// The blobs of each picture of the page.
    #[cfg_attr(not(feature = "inside"), allow(dead_code))]
    pub fn blobs(&self) -> &[Blobs] {
        &self.blobs
    }

    pub fn count(&self) -> usize {
        self.pieces.len()
    }

    fn own(&self, which: &[usize]) -> Vec<&Piece> {
        which.iter().filter_map(|i| self.pieces.get(*i)).collect()
    }

    /// The box of some pieces in a frame.
    pub fn span(&self, which: &[usize], frame: &Frame) -> Span {
        span(self.page, &self.blobs, &self.own(which), frame)
    }

    /// A line was taken out of the ink of these pieces of a picture, or a line of the drawing runs through their
    /// strokes: they can be what is left of the line, or a part of it. `cap`: how high a capital of the row is.
    pub fn torn(&self, which: &[usize], frame: &Frame, cap: f64) -> bool {
        let torn = |[p, b]: [usize; 2]| {
            let found = self.blobs.get(p);
            found.is_some_and(|f| f.torn.get(b).copied().unwrap_or(false))
        };
        let own = self.own(which);
        own.iter().filter_map(|piece| piece.blob).any(torn) || self.lined(which, frame, cap)
    }

    /// A line of the drawing runs through these pieces of a row, or was taken out of their ink: a sign can be hidden in
    /// it, or have lost a part.
    pub fn crossed(&self, which: &[usize], frame: &Frame, cap: f64) -> bool {
        let own = self.own(which);
        let torn = |[p, b]: [usize; 2]| self.blobs.get(p).is_some_and(|found| found.crossed(b));
        own.iter().filter_map(|piece| piece.blob).any(torn) || self.lined(which, frame, cap)
    }

    /// Other ink stands at this row of pieces in any picture of the page (`company`), and can hide a sign of it. A scan is often
    /// stored as bands, and a word can end at the edge of one. Or a piece of the row itself is pale.
    pub fn other_ink(&self, which: &[usize], frame: &Frame, cap: f64) -> bool {
        let (own, row) = (self.own(which), self.span(which, frame));
        let pictures = self.blobs.iter().zip(&self.page.pictures).enumerate();
        let mut dark: Vec<f64> = Vec::new();
        for (p, (blobs, picture)) in pictures {
            let blob = |piece: &&Piece| piece.blob.filter(|b| b[0] == p).map(|b| b[1]);
            let own: Vec<usize> = own.iter().filter_map(blob).collect();
            if other_ink(blobs, picture, &own, frame, &row, cap) {
                return true;
            }
            dark.extend(darks(blobs, picture, &own));
        }
        faded(&dark)
    }

    fn lined(&self, which: &[usize], frame: &Frame, cap: f64) -> bool {
        // A line that only touches the heads or the feet of the letters runs beside the row, not through it.
        let mut inner = self.span(which, frame);
        let trim = (TRIM * cap).min(inner.high() / 4.0);
        (inner.v0, inner.v1) = (inner.v0 + trim, inner.v1 - trim);
        let level = self.span(which, &LEVEL);
        inner.is_something() && self.lines.crosses(self.page, frame, &inner, &level)
    }

    /// For a sign of a picture: how dark the picture is at a place of the row, from 0 (paper) to 1 (ink), whatever was taken for
    /// ink, and how far two pixels are apart (`weak`).
    pub fn raw(&self, which: &[usize], frame: &Frame) -> Option<(impl Fn(Point) -> f64, f64)> {
        let [p, _] = self.own(which).iter().find_map(|piece| piece.blob)?;
        let picture = self.page.pictures.get(p)?;
        let dark = self.blobs.get(p)?.dark(picture, frame)?;
        Some((dark, picture.step()))
    }

    /// (what the readers get for the sign that these pieces are, how many pixels high a capital is where it is a picture)
    pub fn seen(
        &self,
        which: &[usize],
        frame: &Frame,
        lines: &Lines,
    ) -> Option<([f32; INPUT], Option<f64>)> {
        let own = self.own(which);
        if let Some([p, _]) = own.iter().find_map(|piece| piece.blob) {
            let of_picture = own
                .iter()
                .filter_map(|piece| piece.blob)
                .filter(|b| b[0] == p);
            let ids: Vec<usize> = of_picture.map(|b| b[1]).collect();
            let picture = self.page.pictures.get(p)?;
            let seen = self.blobs.get(p)?.seen(picture, &ids, frame, lines)?;
            return Some((seen, Some(lines.cap() / picture.step())));
        }
        let strokes = own.iter().flat_map(|piece| &piece.strokes);
        let strokes = strokes.filter_map(|i| self.page.strokes.get(*i)).collect();
        // The outlines of one filled shape are painted together, so that its holes stay open.
        let mut shapes: BTreeMap<usize, Vec<&[Point]>> = BTreeMap::new();
        for [fill, ring] in own.iter().flat_map(|piece| &piece.rings) {
            if let Some(ring) = self.page.fills.get(*fill).and_then(|f| f.rings.get(*ring)) {
                shapes.entry(*fill).or_default().push(ring);
            }
        }
        let ink = Ink {
            strokes,
            shapes: shapes.into_values().collect(),
        };
        Some((ink.seen(frame, lines)?, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::Picture;

    /// A 7 of 50 pixels among what is left of a page: marks of 8 pixels. By their height its strokes are lines of the drawing.
    #[test]
    fn a_large_sign_stays_whole_when_the_letters_of_the_page_are_known() {
        let (w, h) = (200, 100);
        let of_seven = |x: usize, y: usize| {
            (20..70).contains(&y) && ((60..64).contains(&x) || y < 24 && (30..64).contains(&x))
        };
        let of_mark = |x: usize, y: usize| (80..88).contains(&y) && x % 30 < 6;
        let ink = |i: usize| of_seven(i % w, i / w) || of_mark(i % w, i / w);
        let mut page = Page {
            width: w as f64,
            height: h as f64,
            pictures: vec![Picture {
                w,
                h,
                grey: (0..w * h).map(|i| if ink(i) { 0 } else { 255 }).collect(),
                to_page: [1.0, 0.0, 0.0, 1.0, 0.5, 0.5],
            }],
            ..Page::default()
        };
        let whole = |page: &Page| {
            let blobs = Blobs::of(&page.pictures[0], largest(page), page.cap.or(page.usual));
            let is_seven =
                |(b, torn): (&crate::blobs::Blob, &bool)| b.sides() == [30, 20, 63, 69] && !torn;
            blobs.list.iter().zip(&blobs.torn).any(is_seven)
        };
        assert!(!whole(&page));
        page.usual = Some(25.0);
        assert!(whole(&page));
    }
}
