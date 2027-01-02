//! The door of the crate: a `Page` of ink goes in, and each text that was found comes out, with what is doubtful about it.
//! Provenance: original code.

use crate::doubt::Doubt;
use crate::ink::{Page, Refusal};
use crate::limits::sizes;
use crate::read::{Found, Read, Reader};
use crate::seam::{Alt, Area, Margin};
use crate::usual::or_usual;

/// One text of the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// A sign that could not be read stands as `\u{fffd}`.
    pub letters: String,
    pub area: Area,
    /// Degrees against the clock: 0 is level, 90 is read from the right of the sheet.
    pub angle: f64,
    /// This text is a limit that stands in lower digits behind a size: which of the `texts` of the answer is that size.
    pub limit_of: Option<usize>,
    /// The file named these letters itself: nothing was read.
    pub named: bool,
    /// How far this reading is ahead of the second best.
    pub margin: Margin,
    /// What else single letters can be.
    pub alts: Vec<Alt>,
    /// What else the whole text can say, the likeliest first.
    pub others: Vec<String>,
    pub doubts: Vec<Doubt>,
}

impl Text {
    /// Nothing else fits as well, and there is no doubt. A text that is not sure has to be shown to a person.
    pub fn is_sure(&self) -> bool {
        self.margin != Margin::Narrow && self.doubts.is_empty()
    }

    /// A thread that is not in the list gets its doubt and the near ones that are, last of the `others`. Nothing else changes.
    fn looked_up(mut self) -> Self {
        let near = match self.named {
            true => None,
            false => or_usual(&self.letters, &self.alts),
        };
        if let Some(mut near) = near {
            self.doubts.push(Doubt::Unusual);
            near.retain(|n| !self.others.contains(n));
            self.others.append(&mut near);
            if self.margin == Margin::Only && !self.others.is_empty() {
                self.margin = Margin::Clear;
            }
        }
        self
    }
}

/// All that was found on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub texts: Vec<Text>,
    /// How much ink of the page was not looked at as letters: lines of the drawing, and rows that say nothing.
    pub left: usize,
}

impl From<Found> for Text {
    fn from(found: Found) -> Self {
        let claim = &found.claim;
        let value = claim.value();
        let text = Self {
            letters: value.letters.clone(),
            area: value.area,
            angle: found.turned,
            limit_of: None,
            named: found.named,
            margin: claim.margin(),
            alts: value.alts.clone(),
            others: claim.others().iter().map(|o| o.letters.clone()).collect(),
            doubts: claim.doubts().to_vec(),
        };
        text.looked_up()
    }
}

impl From<Read> for Answer {
    fn from(read: Read) -> Self {
        let sizes = sizes(&read.texts);
        let texts = read.texts.into_iter().map(Text::from).zip(sizes);
        Self {
            texts: texts
                .map(|(text, limit_of)| Text { limit_of, ..text })
                .collect(),
            left: read.left,
        }
    }
}

impl Reader {
    /// Reads a page, whole or not at all.
    pub fn read(&self, page: &Page) -> Result<Answer, Refusal> {
        self.found(page).map(Answer::from)
    }

    /// The same without any row aslant: what `read` is sure of has to be sure here too (tests/judge/aslant.py).
    #[cfg(feature = "inside")]
    #[doc(hidden)]
    pub fn read_level(&self, page: &Page) -> Result<Answer, Refusal> {
        self.found_level(page).map(Answer::from)
    }
}
