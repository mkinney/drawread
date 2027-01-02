//! A row of signs as the reader gets it, and what leads a sign that stands alone.
//! Provenance: original code.

use crate::frame::{Frame, LEVEL, Lines, Span, UPRIGHT};
use crate::ink::Named;

/// A row of signs, in the order in which they are read.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub frame: Frame,
    pub lines: Lines,
    /// The pieces of each sign that are read, by their numbers.
    pub signs: Vec<Vec<usize>>,
    /// The pieces of a ring or box around each sign: mostly none.
    pub rings: Vec<Vec<usize>>,
    pub spans: Vec<Span>,
    /// The height of its capitals is known: from the row itself, from the one who asks, or from a text near it.
    pub led: bool,
    /// A text that the PDF names stands near it.
    pub beside: bool,
    /// A piece that stood in the row was too large for a sign and was left out: a line that runs through the row.
    pub crossed: bool,
    /// The small marks that were put to this row from elsewhere: when the row says nothing, they are read by themselves.
    pub guests: Vec<usize>,
    /// It was found by its own direction (`aslant`).
    pub aslant: bool,
    /// Three signs or more of it agree on one direction, one height and one spacing (`aslant`).
    pub agree: bool,
    /// Signs of it can belong to another row, or signs of another row to it, as one of the two stands aslant.
    pub torn: bool,
    /// The limit of a size: a piece of that size.
    pub limit: Option<usize>,
    /// A size or its limit: the limit stands behind, so it is known which end is the first.
    pub paired: bool,
}

impl Row {
    /// The row without the small marks that were put to it. A sign that was made of a mark and a piece of the row keeps
    /// the piece. `span`: the box of some pieces in the frame of the row.
    pub fn without_guests(&self, span: &dyn Fn(&[usize]) -> Span) -> Row {
        let own = |sign: &Vec<usize>| -> Vec<usize> {
            let stays = sign.iter().filter(|p| !self.guests.contains(p));
            stays.copied().collect()
        };
        let signs: Vec<Vec<usize>> = self.signs.iter().map(own).collect();
        let keep: Vec<bool> = signs.iter().map(|s| !s.is_empty()).collect();
        let kept = |all: &Vec<Vec<usize>>| -> Vec<Vec<usize>> {
            let all = all.iter().zip(&keep).filter(|(_, k)| **k);
            all.map(|(s, _)| s.clone()).collect()
        };
        let (signs, rings) = (kept(&signs), kept(&self.rings));
        let whole =
            |(sign, ring): (&Vec<usize>, &Vec<usize>)| span(&[&sign[..], &ring[..]].concat());
        let mut lines = self.lines;
        lines.placed = signs.len() > 1;
        Row {
            lines,
            spans: signs.iter().zip(&rings).map(whole).collect(),
            signs,
            rings,
            guests: Vec::new(),
            // A point that is read apart from a row aslant can be its own.
            torn: self.torn || self.aslant && !self.guests.is_empty(),
            ..self.clone()
        }
    }

    /// A sign in its ring is no mark that was put to a row: it is a sign of its own.
    pub fn ringed_are_hosts(&mut self) {
        let ringed = self.signs.iter().zip(&self.rings);
        let ringed: Vec<usize> = ringed
            .filter(|(_, ring)| !ring.is_empty())
            .flat_map(|(sign, _)| sign.clone())
            .collect();
        self.guests.retain(|p| !ringed.contains(p));
    }

    /// All its pieces, those of rings too.
    pub fn pieces(&self) -> Vec<usize> {
        let all = self.signs.iter().chain(&self.rings);
        all.flatten().copied().collect()
    }
}

/// What says how a sign alone is to be read: a row or a named text near it, with its box on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lead {
    pub area: Span,
    pub frame: Frame,
    pub cap: f64,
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
