//! What can be doubtful about letters that were read by their shape.
//! Provenance: original code.

/// A doubt about one text. That a sign has a second candidate which is nearly as good is no doubt of this list: it is
/// `Margin::Narrow`, and the candidates are the `alts` of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doubt {
    /// A sign of the text is not known: it stands as `�`, or no candidate for it is sure.
    Unknown,
    /// Only bars and rings: ink that a drawing has also where nothing is written.
    Bare,
    /// The row reads from its other end too, or only from there. The other reading is among the `others`.
    Turned,
    /// A picture in which a capital is lower than seven pixels.
    Coarse,
    /// A picture so coarse that a point is lost in it, and a gap in the text where one can have stood. The reading with
    /// the point is among the `others`.
    Point,
    /// A ring or a box is drawn around a sign of the text: the two together can be a sign of their own.
    Framed,
    /// A line runs through the row or touches it: a sign can be hidden in it.
    Crossed,
    /// Ink of the size of a sign stands at the text and could not be read: the text can go on in it.
    /// Or a number of the page was joined at its point, and without that there is no such text from these signs (`twice.rs`).
    Beside,
    /// A sign is wider than the same sign elsewhere on the page: it can be two that hang together (`2.` or `IN`).
    Joined,
    /// A row was found aslant here or beside it, and a sign can belong to the one or to the other. Each such text has this doubt
    /// (`both.rs`). What is read of its signs without rows aslant, where that is anything, is the first of the `others`.
    Aslant,
    /// A small ring stands at the head of a number, and it is not settled whether it is the sign of its degrees or a limit
    /// of 0. Each text of the group has this doubt: the number, the ring, and the small signs that stand with them.
    Limit,
}

impl Doubt {
    /// One plain sentence for the person.
    pub fn says(self) -> &'static str {
        match self {
            Self::Unknown => "A sign of this text could not be read. Compare it with the drawing.",
            Self::Bare => {
                "This can be a text or lines of the drawing. Compare it with the drawing."
            }
            Self::Turned => "This text can be read from both ends. Check which way it stands.",
            Self::Coarse => {
                "The letters of this text are too small in the picture to be read surely. Compare it with the drawing."
            }
            Self::Point => {
                "A decimal point can be lost in this text, because the picture is coarse. Compare it with the drawing."
            }
            Self::Framed => {
                "A ring or a box is drawn around a sign of this text. Check what the two mean together."
            }
            Self::Beside => {
                "Beside this text is a sign that could not be read. Compare it with the drawing."
            }
            Self::Joined => {
                "Two signs of this text can hang together and be read as one. Compare it with the drawing."
            }
            Self::Aslant => {
                "Signs of this text can belong to another row, which stands at another angle. Compare it with the drawing."
            }
            Self::Limit => {
                "A small ring beside this number can be its degree sign or a limit of 0. Compare it with the drawing."
            }
            Self::Crossed => {
                "A line runs through this text, and a sign can be hidden in it. Compare it with the drawing."
            }
        }
    }
}
