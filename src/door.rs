//! The door of the crate: a `Page` of ink goes in, and each text that was found comes out, with what is doubtful about it.
//! Provenance: original code.

use crate::doubt::Doubt;
use crate::ink::{Page, Refusal};
use crate::read::{Found, Reader};
use crate::seam::{Alt, Area, Margin};

/// One text of the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// A sign that could not be read stands as `\u{fffd}`.
    pub letters: String,
    pub area: Area,
    /// Degrees against the clock: 0 is level, 90 is read from the right of the sheet.
    pub angle: f64,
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
        Self {
            letters: value.letters.clone(),
            area: value.area,
            angle: found.turned,
            named: found.named,
            margin: claim.margin(),
            alts: value.alts.clone(),
            others: claim.others().iter().map(|o| o.letters.clone()).collect(),
            doubts: claim.doubts().to_vec(),
        }
    }
}

impl Reader {
    /// Reads a page, whole or not at all.
    pub fn read(&self, page: &Page) -> Result<Answer, Refusal> {
        let read = self.found(page)?;
        Ok(Answer {
            texts: read.texts.into_iter().map(Text::from).collect(),
            left: read.left,
        })
    }
}
