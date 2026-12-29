//! A page with its pieces of ink: where a sign made of some pieces lies in a row, and its small picture, whichever of the
//! three forms its ink has.
//! Provenance: original code.

use crate::blobs::Blobs;
use crate::frame::{Frame, Lines, Span};
use crate::ink::{Page, Refusal};
use crate::look::Ink;
use crate::net::INPUT;
use crate::pieces::{Piece, Pieces, largest, span};
use pdf2sc_sheet::Point;
use std::collections::BTreeMap;

pub struct Sheet<'a> {
    page: &'a Page,
    blobs: Vec<Blobs>,
    pieces: Vec<Piece>,
}

impl<'a> Sheet<'a> {
    /// The page with its pieces, and how much of its ink is too large for a letter.
    pub fn of(page: &'a Page) -> Result<(Self, usize), Refusal> {
        page.check()?;
        let blobs: Vec<Blobs> = page
            .pictures
            .iter()
            .map(|p| Blobs::of(p, largest(page)))
            .collect();
        let pieces = Pieces::of(page, &blobs)?;
        Ok((
            Self {
                page,
                blobs,
                pieces: pieces.list,
            },
            pieces.large,
        ))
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
