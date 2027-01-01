//! Places on a page, and a claim: the text that is taken, what else it can be, how far the second best is behind, and what is
//! doubtful about it. There is no percent. A claim is sure when nothing else fits or the next one is clearly worse, and when
//! it has no doubt.
//! Provenance: original code, taken over from the crate `sheet` of pdf2sc, and only what this crate needs of it.

use crate::doubt::Doubt;

/// A place on the page, in points of 1/72 inch from its top left corner, y down.
pub type Point = [f64; 2];

/// A box on the page, in points from its top left corner, y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Area {
    /// From left, top, right, bottom.
    pub fn of(sides: [f64; 4]) -> Self {
        let [left, top, right, bottom] = sides;
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
}

/// Another reading of one letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alt {
    /// Which letter of the text, counted from 0.
    pub at: usize,
    pub letter: char,
}

/// How far the reading that was taken is ahead of the second best.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Margin {
    /// Nothing else fits.
    Only,
    /// Something else fits, and clearly worse.
    Clear,
    /// The second best is as good, or nearly: a mark or a question, never a silent choice.
    Narrow,
}

/// Letters that stand together, and for each what else its shape can be.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub letters: String,
    pub area: Area,
    pub alts: Vec<Alt>,
}

/// What is said about one text. A doubt can be added, and there is no way to take one away.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    value: Written,
    others: Vec<Written>,
    narrow: bool,
    doubts: Vec<Doubt>,
}

impl Claim {
    /// Nothing else fits.
    pub fn only(value: Written) -> Self {
        Self {
            value,
            others: Vec::new(),
            narrow: false,
            doubts: Vec::new(),
        }
    }

    /// `others`: what else it can be, the likeliest first. Without others the margin is `Only`, whatever is said; with others it
    /// is never `Only`: `Narrow` then, which is the careful one.
    pub fn among(value: Written, others: Vec<Written>, margin: Margin) -> Self {
        Self {
            value,
            narrow: !others.is_empty() && margin != Margin::Clear,
            others,
            doubts: Vec::new(),
        }
    }

    pub fn value(&self) -> &Written {
        &self.value
    }

    pub fn others(&self) -> &[Written] {
        &self.others
    }

    pub fn margin(&self) -> Margin {
        match (self.narrow, self.others.is_empty()) {
            (true, _) => Margin::Narrow,
            (_, true) => Margin::Only,
            _ => Margin::Clear,
        }
    }

    /// The oldest first. A narrow choice is none of them: `margin` tells it.
    pub fn doubts(&self) -> &[Doubt] {
        &self.doubts
    }

    pub fn is_sure(&self) -> bool {
        !self.narrow && self.doubts.is_empty()
    }

    /// One more reading that is as good: the claim is narrow from now on.
    pub fn or(&mut self, other: Written) {
        self.narrow = true;
        if !self.others.iter().any(|o| o.letters == other.letters) {
            self.others.push(other);
        }
    }

    /// One more reading that is as good, and the first of them.
    pub fn or_first(&mut self, other: Written) {
        self.narrow = true;
        self.others.retain(|o| o.letters != other.letters);
        self.others.insert(0, other);
    }

    pub fn doubt(&mut self, what: Doubt) {
        self.doubts.push(what);
    }

    /// The row can stand on its head, and says this then.
    pub fn turned(&mut self, letters: String) {
        let area = self.value.area;
        let alts = Vec::new();
        self.others.insert(
            0,
            Written {
                letters,
                area,
                alts,
            },
        );
        self.doubt(Doubt::Turned);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_choice_or_a_doubt_is_not_sure() {
        let text = |letters: &str| Written {
            letters: letters.to_string(),
            area: Area::of([0.0; 4]),
            alts: Vec::new(),
        };
        let mut one = Claim::only(text("7"));
        assert!(one.is_sure() && one.margin() == Margin::Only);
        one.doubt(Doubt::Bare);
        assert!(!one.is_sure() && one.doubts() == [Doubt::Bare]);
        let of = |margin| Claim::among(text("7"), vec![text("1")], margin);
        assert!(of(Margin::Clear).is_sure());
        assert_eq!(of(Margin::Only).margin(), Margin::Narrow);
        assert!(!of(Margin::Narrow).is_sure());
        let alone = Claim::among(text("7"), Vec::new(), Margin::Narrow);
        assert!(alone.is_sure() && alone.margin() == Margin::Only);
    }
}
